//! Fonts in themes, including web fonts. The Design Tokens format has no way to load fonts, so
//! they are listed under `$extensions`, where the format allows additions.

use serde_json::{Value, value::RawValue};

use crate::{
    Problem,
    suggest::closest,
    theme::{Reader, Wrong},
};

const MAX_IMPORTS: usize = 3;

const EXAMPLE: &str = "{ \"name\": \"Fraunces\", \
                       \"url\": \"https://fonts.googleapis.com/css2?family=Fraunces\" }";

/// Where web fonts can come from: the host of the stylesheets, and the host of the fonts that
/// those load.
const HOSTS: [(&str, &str); 2] = [
    ("fonts.googleapis.com", "fonts.gstatic.com"),
    ("fonts.bunny.net", "fonts.bunny.net"),
];

/// Names that CSS defines. They must not be in quotes.
const KEYWORDS: [&str; 12] = [
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
    "-apple-system",
    "BlinkMacSystemFont",
];

/// Fonts that many computers and phones have, so using them without an import makes sense.
const INSTALLED: [&str; 24] = [
    "Arial",
    "Avenir",
    "Avenir Next",
    "Baskerville",
    "Calibri",
    "Cambria",
    "Charter",
    "Comic Sans MS",
    "Consolas",
    "Courier New",
    "Didot",
    "Futura",
    "Garamond",
    "Georgia",
    "Gill Sans",
    "Helvetica",
    "Helvetica Neue",
    "Menlo",
    "Palatino",
    "Segoe UI",
    "Tahoma",
    "Times New Roman",
    "Trebuchet MS",
    "Verdana",
];

/// A web font that a theme loads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontImport {
    pub name: String,
    /// Address of a stylesheet. It's safe to use in HTML attributes once `&` is escaped.
    pub url: String,
    pub style_host: &'static str,
    pub file_host: &'static str,
}

/// Reads a `fontFamily` value.
pub(crate) fn read_list(value: &Value) -> Result<Vec<String>, Wrong> {
    const MESSAGE: &str = "must be a font name, or a list of them";
    let names = match value {
        Value::String(name) if name.contains(',') => {
            let names: Vec<String> = name.split(',').map(clean).collect();
            let message = "has several fonts, so it must be a list";
            return Err(if names.iter().all(|name| is_name(name)) {
                Wrong::meant(message, format!("[\"{}\"]", names.join("\", \"")))
            } else {
                Wrong::new(message)
            });
        }
        Value::String(name) => vec![Some(name.trim().to_owned())],
        Value::Array(names) => names
            .iter()
            .map(|name| name.as_str().map(|name| name.trim().to_owned()))
            .collect(),
        _ => return Err(Wrong::new(MESSAGE)),
    };
    let names: Option<Vec<String>> = names.into_iter().collect();
    let Some(names) = names.filter(|names| !names.is_empty()) else {
        return Err(Wrong::new(MESSAGE));
    };
    match names.iter().find(|name| !is_name(name)) {
        Some(name) => Err(Wrong::new(format!(
            "has the font name \"{name}\", but names can only have letters, numbers, spaces and -"
        ))),
        None => Ok(names),
    }
}

fn clean(name: &str) -> String {
    name.trim().trim_matches(['"', '\'']).trim().to_owned()
}

/// Only names that can't break out of quotes in CSS.
fn is_name(name: &str) -> bool {
    let is_fine = |c: char| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.');
    !name.is_empty() && name.chars().all(is_fine)
}

pub(crate) fn to_css(names: &[String]) -> String {
    let names = names.iter().map(|name| {
        if KEYWORDS.contains(&name.as_str()) {
            name.clone()
        } else {
            format!("\"{name}\"")
        }
    });
    names.collect::<Vec<_>>().join(", ")
}

/// Reads `$extensions` of the whole theme. Other tools can keep their own data there.
pub(crate) fn read_extensions<'a>(reader: &mut Reader<'a>, raw: &'a RawValue) {
    for (vendor, raw) in reader.entries("$extensions", raw) {
        if vendor != "microshopic" {
            if closest(&vendor, &["microshopic"]).is_some() {
                let message = format!("There is no extension called \"{vendor}\"");
                reader.report(raw, message, "Did you mean \"microshopic\"?");
            }
            continue;
        }
        for (key, raw) in reader.entries("microshopic", raw) {
            if key == "importFonts" {
                read_imports(reader, raw);
            } else {
                let help = if closest(&key, &["importFonts"]).is_some() {
                    "Did you mean \"importFonts\"?"
                } else {
                    "Remove it. The only setting here is \"importFonts\""
                };
                reader.report(raw, format!("There is no setting called \"{key}\""), help);
            }
        }
    }
}

fn read_imports<'a>(reader: &mut Reader<'a>, raw: &'a RawValue) {
    let Ok(imports) = serde_json::from_str::<Vec<&RawValue>>(raw.get()) else {
        let help = format!("For example: \"importFonts\": [{EXAMPLE}]");
        reader.report(raw, "importFonts must be a list in square brackets", help);
        return;
    };
    if let Some(extra) = imports.get(MAX_IMPORTS) {
        reader.report(
            extra,
            format!("A theme can import at most {MAX_IMPORTS} fonts"),
            "Remove the others. Each one makes the shop slower to open",
        );
    }
    for raw in imports {
        let mut name = None;
        let mut address = None;
        let mut has_problem = false;
        for (key, value) in reader.entries("Each font", raw) {
            let text = serde_json::from_str::<String>(value.get()).ok();
            match (key.as_str(), text) {
                ("name", Some(text)) => name = Some(text.trim().to_owned()),
                ("url", Some(text)) => address = Some((value, text.trim().to_owned())),
                ("name" | "url", None) => {
                    has_problem = true;
                    let message = format!("The {key} must be in quotes");
                    reader.report(value, message, format!("For example: {EXAMPLE}"));
                }
                _ => {
                    has_problem = true;
                    let message = format!("A font can't have a \"{key}\"");
                    reader.report(value, message, "Use only \"name\" and \"url\"");
                }
            }
        }
        let (Some(name), Some((place, url))) = (name, address) else {
            if !has_problem && raw.get().starts_with('{') {
                let help = format!("For example: {EXAMPLE}");
                reader.report(raw, "A font needs a \"name\" and a \"url\"", help);
            }
            continue;
        };
        match check_url(&url) {
            Ok((style_host, file_host)) => {
                let line = reader.line(raw);
                let import = FontImport {
                    name,
                    url,
                    style_host,
                    file_host,
                };
                reader.fonts.push((line, import));
            }
            Err((message, help)) => reader.report(place, message, help),
        }
    }
}

/// Returns the hosts that the address needs, or what's wrong with it and how to fix it.
fn check_url(url: &str) -> Result<(&'static str, &'static str), (&'static str, &'static str)> {
    const COPY: &str = "On Google Fonts, choose \"Get embed code\" and copy the address that \
                        starts with https://fonts.googleapis.com/css2";
    let Some(rest) = url.strip_prefix("https://") else {
        return Err(("The address of a font must start with https://", COPY));
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let hosts = HOSTS
        .into_iter()
        .find(|(style_host, _)| *style_host == host);
    let hosts = hosts.ok_or((
        "Fonts can only come from fonts.googleapis.com or fonts.bunny.net",
        COPY,
    ))?;
    if !path.starts_with("css") {
        return Err(("This isn't the address of a font's stylesheet", COPY));
    }
    if path.contains("&amp;") {
        return Err((
            "The address of this font has \"&amp;\" in it",
            "Replace each \"&amp;\" with \"&\"",
        ));
    }
    let is_fine = |c: char| c.is_ascii_alphanumeric() || "/?&=:;,.@+%-_|".contains(c);
    if !path.chars().all(is_fine) {
        return Err((
            "The address of this font has a character that can't be used",
            "Copy it again. Spaces in font names are written as +",
        ));
    }
    Ok(hosts)
}

/// Warns about fonts that are imported but not used, and the other way round. `used` has the
/// first choice of each font setting with its line.
pub(crate) fn check_use(imports: &[(usize, FontImport)], used: &[(usize, &str)]) -> Vec<Problem> {
    let mut warnings = Vec::new();
    for (line, import) in imports {
        if !used.iter().any(|(_, name)| *name == import.name) {
            warnings.push(Problem::new(
                *line,
                format!("The font \"{}\" is imported but not used", import.name),
                "Put its name first in font.body or font.heading, or remove the import",
            ));
        }
    }
    for (line, name) in used {
        let is_known = KEYWORDS.contains(name)
            || INSTALLED.contains(name)
            || imports.iter().any(|(_, import)| import.name == *name);
        if !is_known {
            warnings.push(Problem::new(
                *line,
                format!("Most customers don't have the font \"{name}\""),
                "Add it to importFonts with exactly this name, or they will see another font",
            ));
        }
    }
    warnings
}
