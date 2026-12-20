use std::{io, path::Path};

use crate::{
    check::{check_image, is_image, split_extension},
    files,
    report::{Finding, Report},
};

/// The first one that exists is used, like with the main image of a product.
const NAMES: [&str; 2] = ["logo.png", "logo.jpg"];

/// Returns the file name of the logo, if the shop has one that's fine. `name_hidden_at` is the line
/// in `shop.toml` that asks to show only the logo.
pub fn check_logo(
    folder: &Path,
    name_hidden_at: Option<usize>,
    report: &mut Report,
) -> io::Result<Option<String>> {
    let entries = files::list(folder)?.into_iter();
    let files: Vec<String> = entries
        .filter(|entry| !entry.is_folder)
        .map(|entry| entry.name)
        .collect();
    let exact = NAMES
        .into_iter()
        .find(|name| files.iter().any(|file| file == name));
    if let Some(name) = exact {
        let found = check_image(folder, name)?.findings;
        let is_fine = found.is_empty();
        report.findings.extend(found);
        return Ok(is_fine.then(|| name.to_owned()));
    }

    let similar = files.iter().find(|file| {
        let (stem, extension) = split_extension(file);
        stem.eq_ignore_ascii_case("logo") && is_image(&extension)
    });
    if let Some(file) = similar {
        // Otherwise it would silently be left out of the shop.
        let found = check_image(folder, file)?.findings;
        if found.is_empty() {
            let is_png = split_extension(file).1 == "png";
            let name = if is_png { "logo.png" } else { "logo.jpg" };
            report.add(
                file,
                "The logo must be called logo.png or logo.jpg",
                format!("Rename this file to {name}"),
            );
        }
        report.findings.extend(found);
    } else if name_hidden_at.is_some() {
        report.findings.push(Finding {
            path: "shop.toml".into(),
            line: name_hidden_at,
            message: "The name can't be hidden, because the shop has no logo".into(),
            help: "Upload the logo as logo.png, next to shop.toml, or remove this line".into(),
        });
    }
    Ok(None)
}
