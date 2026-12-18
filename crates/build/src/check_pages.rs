use std::{io, path::Path};

use microshopic_core::check_page;

use crate::{
    check::{
        CheckedProduct, RESERVED, add_problems, check_images, is_image, is_markdown, read_text,
        split_extension,
    },
    files,
    report::Report,
};

pub const FOLDER: &str = "pages";

/// Pages that every shop needs, and what they're for.
const REQUIRED: [(&str, &str); 3] = [
    ("about", "who runs the shop and how to contact you"),
    ("privacy", "what you do with customers' personal data"),
    ("terms", "your terms of sale, such as delivery and returns"),
];

#[derive(Default)]
pub struct CheckedPages {
    /// In the order of the menu.
    pub pages: Vec<CheckedPage>,
    /// File names.
    pub images: Vec<String>,
}

pub struct CheckedPage {
    /// Text of the link in the menu.
    pub title: String,
    /// Address without the slash.
    pub slug: String,
    pub markdown: String,
}

/// Checks the Markdown files in the pages folder. Each one becomes a page with a link in the menu.
pub fn check_pages(
    folder: &Path,
    products: &[CheckedProduct],
    report: &mut Report,
) -> io::Result<CheckedPages> {
    let mut checked = CheckedPages::default();
    let mut names = Vec::new();
    let path = folder.join(FOLDER);
    let entries = if path.is_dir() {
        files::list(&path)?
    } else {
        Vec::new()
    };
    for entry in entries {
        let (stem, extension) = split_extension(&entry.name);
        if entry.is_folder {
            report.add(
                format!("{FOLDER}/{}", entry.name),
                "The pages folder can't have other folders in it",
                "Move its files to the pages folder",
            );
        } else if is_image(&extension) {
            checked.images.push(entry.name);
        } else if is_markdown(&extension) && !stem.eq_ignore_ascii_case("readme") {
            names.push(entry.name);
        }
    }
    check_images(folder, FOLDER, &checked.images, report)?;

    for name in names {
        let path = format!("{FOLDER}/{name}");
        let stem = split_extension(&name).0;
        let slug = stem.to_lowercase().replace('_', "-");
        check_name(&path, stem, &slug, &checked.pages, products, report);
        let markdown = read_text(folder, &path, report)?.unwrap_or_default();
        if !report.findings.iter().any(|finding| finding.path == path) {
            add_problems(&path, check_page(&markdown, &checked.images), report);
        }
        checked.pages.push(CheckedPage {
            title: to_title(stem),
            slug,
            markdown,
        });
    }

    for (slug, purpose) in REQUIRED {
        if !checked.pages.iter().any(|page| page.slug == slug) {
            report.add(
                format!("{FOLDER}/{slug}.md"),
                "Every shop needs this page",
                format!(
                    "Add a file called {slug}.md to the pages folder and write there {purpose}"
                ),
            );
        }
    }
    let position = |slug: &str| REQUIRED.iter().position(|(required, _)| *required == slug);
    checked.pages.sort_by_key(|page| {
        let position = position(&page.slug).unwrap_or(REQUIRED.len());
        (position, page.slug.clone())
    });
    Ok(checked)
}

/// The file's name becomes the page's address, so it has to work in a URL and be unique.
fn check_name(
    path: &str,
    stem: &str,
    slug: &str,
    pages: &[CheckedPage],
    products: &[CheckedProduct],
    report: &mut Report,
) {
    let words = stem.split(|c: char| !c.is_ascii_alphanumeric() && c != '-');
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    let suggested = words.join("_");
    if !path.ends_with(".md") || stem != suggested {
        let help = if suggested.is_empty() {
            "Rename the file, for example to shipping_and_returns.md".to_owned()
        } else {
            format!("Rename the file to {suggested}.md")
        };
        report.add(
            path,
            "Page names can only have letters a-z, numbers, hyphens and single underscores, and \
             must end in .md",
            help,
        );
    } else if RESERVED.contains(&slug) {
        report.add(
            path,
            format!("A page can't be called {stem}, because the shop uses that address"),
            format!("Rename the file, for example to {stem}_page.md"),
        );
    } else if pages.iter().any(|page| page.slug == slug) {
        report.add(
            path,
            format!("Two pages have the address /{slug}"),
            "Rename or remove one of the files",
        );
    } else if products.iter().any(|product| product.sku == slug) {
        report.add(
            path,
            format!("This page and a product both have the address /{slug}"),
            if REQUIRED.iter().any(|(required, _)| *required == slug) {
                format!("Rename the folder products/{slug}, because every shop needs this page")
            } else {
                format!("Rename this file or the folder products/{slug}")
            },
        );
    }
}

/// `shipping_and_returns` becomes `Shipping and returns`. The spaces don't break, so a link stays on
/// one line.
fn to_title(stem: &str) -> String {
    let mut letters = stem.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first
        .into_iter()
        .chain(letters)
        .map(|letter| if letter == '_' { '\u{a0}' } else { letter })
        .collect()
}
