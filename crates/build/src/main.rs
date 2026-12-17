//! The `microshopic` command.

mod check;
mod files;
mod report;

use std::{env, path::PathBuf, process::ExitCode};

const USAGE: &str = "\
Usage: microshopic check [FOLDER]

Checks shop.toml and every product in FOLDER (the current folder by default)
and lists everything that has to be fixed.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let folder = match args.as_slice() {
        ["help" | "-h" | "--help"] => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        ["check"] => PathBuf::from("."),
        ["check", folder] if !folder.starts_with('-') => PathBuf::from(folder),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match check::check(&folder) {
        Ok(report) => {
            print!("{}", report.to_text(&folder));
            if env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true") {
                let root = env::var_os("GITHUB_WORKSPACE").map(PathBuf::from);
                print!("{}", report.to_annotations(&folder, root.as_deref()));
            }
            if report.findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!(
                "Can't check the shop: {}",
                report::one_line(&error.to_string())
            );
            ExitCode::from(2)
        }
    }
}
