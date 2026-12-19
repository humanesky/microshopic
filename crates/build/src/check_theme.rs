use std::{io, path::Path};

use microshopic_core::{BUILT_IN_THEMES, Theme, ThemeSetting, parse_theme, theme_name};

use crate::{
    check::add_problems,
    files,
    report::{Finding, Report},
};

const FOLDER: &str = "themes";
const ENDING: &str = ".tokens.json";

/// Returns the theme that the shop uses, if it's fine. A theme in the shop's own folder wins over
/// a built-in one with the same name.
pub fn check_theme(
    folder: &Path,
    setting: Option<&ThemeSetting>,
    report: &mut Report,
) -> io::Result<Option<Theme>> {
    let own = own_files(folder)?;
    let Some(ThemeSetting { name, line }) = setting else {
        // Wait until shop.toml is fine: a `theme` line with a mistake in it looks like none here.
        let unused = own.iter().find(|file| file.ends_with(ENDING));
        if let Some(file) = unused.filter(|_| report.findings.is_empty()) {
            report.warnings.push(Finding {
                path: format!("{FOLDER}/{file}"),
                line: None,
                message: "The shop doesn't use this theme".into(),
                help: help_use(file),
            });
        }
        // The default theme.
        return Ok(parse_theme("{}").ok());
    };

    let file = format!("{name}{ENDING}");
    let path = format!("{FOLDER}/{file}");
    let source = if own.contains(&file) {
        let bytes = files::read(&folder.join(&path))?.unwrap_or_default();
        let Ok(text) = String::from_utf8(bytes) else {
            report.add(
                path,
                "This file isn't saved as UTF-8 text",
                "Save it again with the UTF-8 encoding",
            );
            return Ok(None);
        };
        text
    } else if let Some((_, source)) = BUILT_IN_THEMES.iter().find(|(known, _)| known == name) {
        (*source).to_owned()
    } else {
        report.findings.push(Finding {
            path: "shop.toml".into(),
            line: Some(*line),
            message: format!("There is no theme called \"{name}\""),
            help: help_find(name, &own),
        });
        return Ok(None);
    };
    match parse_theme(&source) {
        Ok(mut theme) => {
            let warnings = theme.warnings.drain(..);
            let warnings = warnings.map(|warning| Finding::at_line(&path, warning));
            report.warnings.extend(warnings);
            Ok(Some(theme))
        }
        Err(problems) => {
            add_problems(&path, problems, report);
            Ok(None)
        }
    }
}

fn own_files(folder: &Path) -> io::Result<Vec<String>> {
    let themes = folder.join(FOLDER);
    if !themes.is_dir() {
        return Ok(Vec::new());
    }
    let entries = files::list(&themes)?.into_iter();
    let files = entries.filter(|entry| !entry.is_folder);
    Ok(files.map(|entry| entry.name).collect())
}

fn help_use(file: &str) -> String {
    let name = theme_name(file).unwrap_or_else(|| "my-theme".into());
    let add = format!("dd this line to shop.toml, above [shipping]: theme = \"{name}\"");
    if file == format!("{name}{ENDING}") {
        format!("A{add}")
    } else {
        format!("Rename it to {name}{ENDING}, and a{add}")
    }
}

fn help_find(name: &str, own: &[String]) -> String {
    let is_meant = |file: &&String| {
        let stem = file.split('.').next().unwrap_or(file);
        stem.eq_ignore_ascii_case(name)
    };
    if let Some(file) = own.iter().find(is_meant) {
        return format!("Rename {FOLDER}/{file} to {FOLDER}/{name}{ENDING}");
    }
    let own = own.iter().filter_map(|file| file.strip_suffix(ENDING));
    let own = own.filter(|name| theme_name(name).as_deref() == Some(*name));
    let built_in = BUILT_IN_THEMES.iter().map(|(name, _)| *name);
    let mut names: Vec<&str> = own.chain(built_in).collect();
    names.sort_unstable();
    names.dedup();
    format!(
        "Add {FOLDER}/{name}{ENDING}, or use one of these: {}",
        names.join(", ")
    )
}
