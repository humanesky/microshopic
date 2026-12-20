use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

use microshopic_core::{FontImport, Status};
use rayon::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{
    check::{CheckedProduct, CheckedShop},
    check_pages, files, pages,
    picture::Picture,
};

/// Everything the build makes goes into this folder in the shop, and it's replaced every time.
pub const OUTPUT: &str = ".microshopic";

/// Folder names of products can't have an underscore, so this never clashes with one.
const ASSETS: &str = "_shop";

const STYLE: &str = include_str!("style.css");
const CART_SCRIPT: &str = include_str!("cart.js");
const EMBED_SCRIPT: &str = include_str!("embed.js");
const MENU_SCRIPT: &str = include_str!("menu.js");

/// A picture on the website.
pub struct Image {
    /// Its path in the product's folder.
    pub path: String,
    /// Smallest first.
    pub sizes: Vec<Size>,
}

pub struct Size {
    pub width: u32,
    pub height: u32,
    pub url: String,
}

/// The logo on the website.
pub struct LogoImage {
    /// The size to show it at.
    pub width: u32,
    pub height: u32,
    pub url: String,
}

/// A product that has a page.
pub struct ListedProduct {
    pub checked: CheckedProduct,
    /// The main image comes first.
    pub images: Vec<Image>,
}

/// Removes the result of an earlier build, so it can't be deployed by mistake if this one fails.
pub fn clean(folder: &Path) -> io::Result<()> {
    let output = folder.join(OUTPUT);
    match fs::remove_dir_all(&output) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(files::at(&output, &error)),
        _ => Ok(()),
    }
}

/// Writes the website and the catalog. Returns the number of product pages.
pub fn build(folder: &Path, shop: CheckedShop) -> io::Result<usize> {
    let output = Output {
        folder: folder.join(OUTPUT),
    };
    let mut products: Vec<CheckedProduct> = shop
        .products
        .into_iter()
        .filter(|checked| checked.product.status != Status::Hidden)
        .collect();
    products.sort_by_key(|checked| {
        let order = checked.product.order;
        (order.is_none(), order, checked.sku.clone())
    });

    let products = products
        .into_par_iter()
        .map(|mut checked| {
            sort_images(&mut checked.images);
            let source = folder.join("products").join(&checked.sku);
            let images = checked.images.par_iter();
            let images = images.map(|path| output.add_image(&source, path));
            Ok(ListedProduct {
                images: images.collect::<io::Result<_>>()?,
                checked,
            })
        })
        .collect::<io::Result<Vec<ListedProduct>>>()?;

    let style = output.add_asset(format!("{}\n{STYLE}", shop.theme.css).as_bytes(), "css")?;
    let cart_script = output.add_asset(CART_SCRIPT.as_bytes(), "js")?;
    let embed_script = output.add_asset(EMBED_SCRIPT.as_bytes(), "js")?;
    let menu_script = output.add_asset(MENU_SCRIPT.as_bytes(), "js")?;
    let page_folder = folder.join(check_pages::FOLDER);
    let page_images = shop.pages.images.par_iter();
    let page_images = page_images
        .map(|path| output.add_image(&page_folder, path))
        .collect::<io::Result<Vec<Image>>>()?;
    let logo = shop.logo.as_deref();
    let logo = logo.map(|name| output.add_logo(&folder.join(name)));
    let logo = logo.transpose()?;
    let page = pages::Context {
        shop: &shop.shop,
        logo: logo.as_ref(),
        style: &style,
        fonts: &shop.theme.fonts,
        cart_script: &cart_script,
        embed_script: &embed_script,
        menu_script: &menu_script,
        pages: &shop.pages.pages,
    };
    output.write("site/index.html", pages::shop(&page, &products))?;
    output.write("site/404.html", pages::not_found(&page))?;
    output.write("site/cart.html", pages::cart(&page, &products))?;
    output.write("site/thank-you.html", pages::thank_you(&page))?;
    for product in &products {
        let path = format!("site/{}.html", product.checked.sku);
        output.write(&path, pages::product(&page, product))?;
    }
    for text in &shop.pages.pages {
        let path = format!("site/{}.html", text.slug);
        output.write(&path, pages::text(&page, text, &page_images))?;
    }
    output.write("site/_headers", headers(&shop.theme.fonts))?;

    let for_sale: BTreeMap<&str, serde_json::Value> = products
        .iter()
        .filter(|listed| listed.checked.product.status == Status::Available)
        .map(|ListedProduct { checked, images }| {
            let image = images.first().and_then(|image| image.sizes.last());
            let entry = json!({
                "name": checked.product.name,
                "price": checked.product.price,
                "image": image.map(|size| &size.url),
            });
            (checked.sku.as_str(), entry)
        })
        .collect();
    let catalog = json!({
        "currency": shop.shop.currency.code(),
        "products": for_sale,
        "shipping": shop.shop.shipping.prices,
        "tax": shop.shop.tax.name(),
    });
    // The Worker reads it from the website. Everything in it is on the pages too.
    output.write("site/catalog.json", catalog.to_string())?;
    Ok(products.len())
}

/// Puts the main image first and the others in alphabetical order.
fn sort_images(images: &mut Vec<String>) {
    images.sort();
    let is_called = |name: &'static str| {
        move |path: &String| path.rsplit('/').next().is_some_and(|file| file == name)
    };
    let main = images
        .iter()
        .position(is_called("main.png"))
        .or_else(|| images.iter().position(is_called("main.jpg")));
    if let Some(main) = main {
        let main = images.remove(main);
        images.insert(0, main);
    }
}

/// The security policy allows only what the pages use: their own files, the theme's fonts, and sending the cart to
/// the Worker, which redirects to Stripe. Other websites may show the shop in a frame, see `embed.js`.
fn headers(fonts: &[FontImport]) -> String {
    let hosts = |host: fn(&FontImport) -> &str| {
        let hosts: BTreeSet<&str> = fonts.iter().map(host).collect();
        hosts
            .iter()
            .map(|host| format!(" https://{host}"))
            .collect::<String>()
    };
    let styles = hosts(|font| font.style_host);
    let fonts = match hosts(|font| font.file_host) {
        hosts if hosts.is_empty() => hosts,
        hosts => format!(" font-src{hosts};"),
    };
    format!(
        "/*
  Content-Security-Policy: default-src 'none'; img-src 'self'; script-src 'self'; \
style-src 'self'{styles};{fonts} base-uri 'none'; form-action 'self' https://checkout.stripe.com
  Referrer-Policy: strict-origin-when-cross-origin
  X-Content-Type-Options: nosniff

/{ASSETS}/*
  Cache-Control: public, max-age=31536000, immutable
"
    )
}

struct Output {
    folder: PathBuf,
}

impl Output {
    fn write(&self, path: &str, content: impl AsRef<[u8]>) -> io::Result<()> {
        let path = self.folder.join(path);
        let parent = path.parent().unwrap_or(&self.folder);
        fs::create_dir_all(parent)
            .and_then(|()| fs::write(&path, content))
            .map_err(|error| files::at(&path, &error))
    }

    /// Adds a file named after its content, so browsers can keep it forever. Returns its address.
    fn add_asset(&self, content: &[u8], extension: &str) -> io::Result<String> {
        let hash = Sha256::digest(content);
        let name: String = hash.iter().take(10).map(|b| format!("{b:02x}")).collect();
        let url = format!("/{ASSETS}/{name}.{extension}");
        self.write(&format!("site{url}"), content)?;
        Ok(url)
    }

    fn add_logo(&self, file: &Path) -> io::Result<LogoImage> {
        let picture = Picture::open(file)?.map_err(|_| not_converted(file))?;
        let logo = picture.into_logo().map_err(|_| not_converted(file))?;
        Ok(LogoImage {
            width: logo.width,
            height: logo.height,
            url: self.add_asset(&logo.bytes, "png")?,
        })
    }

    fn add_image(&self, product: &Path, path: &str) -> io::Result<Image> {
        let file = product.join(path);
        let failed = || not_converted(&file);
        let picture = Picture::open(&file)?.map_err(|_| failed())?;
        let jpegs = picture.to_jpegs().map_err(|_| failed())?;
        let sizes = jpegs.into_iter().map(|jpeg| {
            Ok(Size {
                width: jpeg.width,
                height: jpeg.height,
                url: self.add_asset(&jpeg.bytes, "jpg")?,
            })
        });
        Ok(Image {
            path: path.to_owned(),
            sizes: sizes.collect::<io::Result<_>>()?,
        })
    }
}

fn not_converted(file: &Path) -> io::Error {
    files::at(file, &io::Error::other("this picture can't be converted"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_main_image_first() {
        for (images, expected) in [
            (vec!["b.jpg", "a.png"], vec!["a.png", "b.jpg"]),
            (vec!["a.jpg", "main.jpg"], vec!["main.jpg", "a.jpg"]),
            (
                vec!["main.jpg", "a.jpg", "x/main.png"],
                vec!["x/main.png", "a.jpg", "main.jpg"],
            ),
            (vec!["domain.png", "a.jpg"], vec!["a.jpg", "domain.png"]),
            (vec![], vec![]),
        ] {
            let mut images: Vec<String> = images.into_iter().map(String::from).collect();
            sort_images(&mut images);
            assert_eq!(images, expected);
        }
    }
}
