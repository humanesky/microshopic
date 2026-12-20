use std::{io, path::Path};

use microshopic_core::{
    Currency, InvalidShop, Problem, Product, Shop, Theme, ThemeSetting, parse_product, parse_shop,
};
use rayon::prelude::*;

use crate::{
    check_logo::check_logo,
    check_pages::{CheckedPages, check_pages},
    check_theme::check_theme,
    files,
    picture::{Picture, Unusable},
    report::{Finding, Report, count},
};

const MAX_PRODUCTS: usize = 20;
const MAX_IMAGES: usize = 6;
const MAX_IMAGE_MB: u64 = 5;

/// Addresses of the Worker and of pages that aren't products.
pub const RESERVED: [&str; 6] = ["404", "cart", "checkout", "index", "thank-you", "webhook"];

const SMALLER: &str = "Make it smaller and upload it again. 2000 pixels on the long side is enough";

const IMAGES: [&str; 3] = ["jpg", "jpeg", "png"];
const UNSUPPORTED_IMAGES: [&str; 10] = [
    "heic", "heif", "webp", "avif", "gif", "svg", "tif", "tiff", "bmp", "raw",
];

/// A shop without any problems.
pub struct CheckedShop {
    pub shop: Shop,
    pub products: Vec<CheckedProduct>,
    pub pages: CheckedPages,
    pub theme: Theme,
    /// The logo's file name.
    pub logo: Option<String>,
}

pub struct CheckedProduct {
    pub sku: String,
    pub product: Product,
    /// Paths in the product's folder.
    pub images: Vec<String>,
}

/// Checks a whole shop, and returns it if everything is fine. Fails only if a file or folder
/// can't be read.
pub fn check(folder: &Path) -> io::Result<(Report, Option<CheckedShop>)> {
    if !folder.is_dir() {
        let message = format!("there is no folder called {}", folder.display());
        return Err(io::Error::new(io::ErrorKind::NotFound, message));
    }
    let mut report = Report::default();
    let settings = check_settings(folder, &mut report)?;
    let logo = check_logo(folder, settings.name_hidden_at, &mut report)?;
    let theme = check_theme(folder, settings.theme.as_ref(), &mut report)?;
    let products = check_products(folder, settings.currency, &mut report)?;
    let pages = check_pages(folder, &products, &mut report)?;
    let shop = settings
        .shop
        .zip(theme)
        .filter(|_| report.findings.is_empty())
        .map(|(shop, theme)| CheckedShop {
            shop,
            products,
            pages,
            theme,
            logo,
        });
    Ok((report, shop))
}

/// What `shop.toml` says. The parts that are fine can be used even if others have problems.
struct Settings {
    shop: Option<Shop>,
    /// If it's unknown, this is one that accepts whole prices and prices with two decimals, so
    /// products don't get misleading problems.
    currency: Currency,
    theme: Option<ThemeSetting>,
    name_hidden_at: Option<usize>,
}

fn check_settings(folder: &Path, report: &mut Report) -> io::Result<Settings> {
    let path = "shop.toml";
    let Some(source) = read_text(folder, path, report)? else {
        return Ok(Settings {
            shop: None,
            currency: Currency::USD,
            theme: None,
            name_hidden_at: None,
        });
    };
    Ok(match parse_shop(&source) {
        Ok(shop) => Settings {
            currency: shop.currency,
            theme: shop.theme.clone(),
            name_hidden_at: shop.name_hidden_at,
            shop: Some(shop),
        },
        Err(InvalidShop {
            currency,
            theme,
            name_hidden_at,
            problems,
        }) => {
            add_problems(path, problems, report);
            Settings {
                shop: None,
                currency: currency.unwrap_or(Currency::USD),
                theme,
                name_hidden_at,
            }
        }
    })
}

/// Returns the products whose product.md file is fine.
fn check_products(
    folder: &Path,
    currency: Currency,
    report: &mut Report,
) -> io::Result<Vec<CheckedProduct>> {
    let mut checked = Vec::new();
    let products = folder.join("products");
    if !products.is_dir() {
        report.add(
            "products",
            "The products folder is missing",
            "Add your first product as products/blue-mug/product.md",
        );
        return Ok(checked);
    }

    for entry in files::list(&products)? {
        if entry.is_folder {
            report.products += 1;
            checked.extend(check_product(folder, &entry.name, currency, report)?);
        } else {
            check_loose_file(&entry.name, report);
        }
    }

    if report.products > MAX_PRODUCTS {
        let message = format!(
            "There are {} products, but a shop can have at most {MAX_PRODUCTS}",
            report.products
        );
        let extra = count(report.products - MAX_PRODUCTS, "product folder");
        report.add("products", message, format!("Remove {extra}"));
    }
    Ok(checked)
}

/// Reports product files and images that aren't in a product's folder, because they would
/// otherwise be silently left out of the shop.
fn check_loose_file(name: &str, report: &mut Report) {
    let path = format!("products/{name}");
    let (stem, extension) = split_extension(name);
    if is_markdown(&extension) && !stem.eq_ignore_ascii_case("readme") {
        let sku = Some(to_sku(stem)).filter(|sku| !sku.is_empty() && sku != "product");
        let sku = sku.as_deref().unwrap_or("blue-mug");
        report.add(
            path,
            "Each product needs its own folder",
            format!("Move this file to products/{sku}/product.md"),
        );
    } else if is_image(&extension) {
        report.add(
            path,
            "This image doesn't belong to a product",
            "Move it into the product's folder, next to product.md",
        );
    }
}

fn check_product(
    folder: &Path,
    sku: &str,
    currency: Currency,
    report: &mut Report,
) -> io::Result<Option<CheckedProduct>> {
    let path = format!("products/{sku}");
    let mut product = None;
    check_sku(sku, &path, report);

    let files = files::list_all(&folder.join(&path))?;
    let images: Vec<String> = files
        .iter()
        .filter(|file| is_image(&split_extension(file).1))
        .cloned()
        .collect();

    if files.iter().any(|file| file == "product.md") {
        let path = format!("{path}/product.md");
        if let Some(source) = read_text(folder, &path, report)? {
            match parse_product(&source, currency, &images) {
                Ok(valid) => product = Some(valid),
                Err(problems) => add_problems(&path, problems, report),
            }
        }
    } else {
        let is_product =
            |file: &&String| !file.contains('/') && is_markdown(&split_extension(file).1);
        let help = files.iter().find(is_product).map_or_else(
            || "Add a product.md file to this folder".to_owned(),
            |file| format!("Rename {file} to product.md"),
        );
        report.add(&path, "This product has no product.md file", help);
    }

    check_images(folder, &path, &images, report)?;
    if images.len() > MAX_IMAGES {
        let message = format!(
            "This product has {} images, but the most allowed is {MAX_IMAGES}",
            images.len()
        );
        let extra = count(images.len() - MAX_IMAGES, "image");
        report.add(&path, message, format!("Remove {extra}"));
    }
    Ok(product.map(|product| CheckedProduct {
        sku: sku.to_owned(),
        product,
        images,
    }))
}

/// The folder's name becomes the product's address, so it has to work in a URL.
fn check_sku(sku: &str, path: &str, report: &mut Report) {
    let suggested = to_sku(sku);
    if sku != suggested {
        let help = if suggested.is_empty() {
            "Rename the folder, for example to blue-mug".to_owned()
        } else {
            format!("Rename the folder to {suggested}")
        };
        report.add(
            path,
            "Folder names can only have lowercase letters a-z, numbers and single hyphens",
            help,
        );
    } else if RESERVED.contains(&sku) {
        report.add(
            path,
            format!("A product can't be called {sku}, because the shop uses that address"),
            format!("Rename the folder, for example to {sku}-product"),
        );
    }
}

fn to_sku(name: &str) -> String {
    let words = name.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<String> = words
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    words.join("-")
}

pub fn check_images(
    folder: &Path,
    path: &str,
    images: &[String],
    report: &mut Report,
) -> io::Result<()> {
    let reports = images
        .par_iter()
        .map(|image| check_image(folder, &format!("{path}/{image}")))
        .collect::<io::Result<Vec<Report>>>()?;
    for image in reports {
        report.findings.extend(image.findings);
    }
    Ok(())
}

pub fn check_image(folder: &Path, path: &str) -> io::Result<Report> {
    let mut report = Report::default();
    let (size, start) = files::peek(&folder.join(path))?;
    let extension = split_extension(path).1;

    // Renaming a HEIC photo to .jpg is a common mistake, so look at the content too.
    let is_supported =
        start.starts_with(b"\xFF\xD8\xFF") || start.starts_with(b"\x89PNG\r\n\x1A\n");
    if UNSUPPORTED_IMAGES.contains(&extension.as_str()) {
        let format = extension.to_uppercase();
        report.add(
            path,
            format!("{format} images can't be used"),
            "Convert it to JPEG or PNG and upload that instead",
        );
    } else if !is_supported {
        report.add(
            path,
            "This file isn't a real JPEG or PNG image",
            "Changing the ending of the file name doesn't convert an image. \
             Export it as JPEG or PNG and upload it again",
        );
    }

    if size > MAX_IMAGE_MB * 1024 * 1024 {
        // Rounded up, so a file just over the limit isn't shown as being at the limit.
        let tenths = (size * 10).div_ceil(1024 * 1024);
        report.add(
            path,
            format!(
                "This image is {}.{} MB, but the limit is {MAX_IMAGE_MB} MB",
                tenths / 10,
                tenths % 10
            ),
            SMALLER,
        );
    }
    if !report.findings.is_empty() {
        return Ok(report);
    }

    // Open it fully, so that a checked shop can always be built.
    let file = folder.join(path);
    match Picture::open(&file).map_err(|error| files::at(&file, &error))? {
        Ok(_) => {}
        Err(Unusable::TooLarge(width, height)) => report.add(
            path,
            format!("This image is too large: {width} x {height} pixels"),
            SMALLER,
        ),
        Err(Unusable::Damaged) => report.add(
            path,
            "This image can't be opened",
            "It may be damaged or only partly uploaded. Export it again as JPEG or PNG and \
             upload it again",
        ),
    }
    Ok(report)
}

pub fn is_markdown(extension: &str) -> bool {
    matches!(extension, "md" | "markdown")
}

pub fn is_image(extension: &str) -> bool {
    IMAGES.contains(&extension) || UNSUPPORTED_IMAGES.contains(&extension)
}

/// Splits a file name into its stem and its extension in lower case.
pub fn split_extension(name: &str) -> (&str, String) {
    name.rsplit_once('.')
        .map_or((name, String::new()), |(stem, extension)| {
            (stem, extension.to_lowercase())
        })
}

/// Reads a text file. Reports it and returns `None` if it's missing or isn't text.
pub fn read_text(folder: &Path, path: &str, report: &mut Report) -> io::Result<Option<String>> {
    let Some(bytes) = files::read(&folder.join(path))? else {
        report.add(
            path,
            format!("The {path} file is missing"),
            "Add it with these lines: name = \"My shop\", currency = \"USD\", [shipping] and \
             OTHER = \"5.00\"",
        );
        return Ok(None);
    };
    let text = String::from_utf8(bytes).ok();
    if text.is_none() {
        report.add(
            path,
            "This file isn't saved as UTF-8 text",
            "Save it again with the UTF-8 encoding",
        );
    }
    Ok(text)
}

pub fn add_problems(path: &str, problems: Vec<Problem>, report: &mut Report) {
    report.findings.extend(
        problems
            .into_iter()
            .map(|problem| Finding::at_line(path, problem)),
    );
}
