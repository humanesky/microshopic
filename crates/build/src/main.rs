//! The `microshopic` command.

mod build;
mod check;
mod check_logo;
mod check_pages;
mod check_theme;
mod files;
mod pages;
mod picture;
mod report;

use std::{
    env, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

const USAGE: &str = "\
Usage: microshopic check [FOLDER]
       microshopic build [FOLDER]

check  Checks shop.toml and every product in FOLDER (the current folder by
       default) and lists everything that has to be fixed.
build  Does the same, and if everything is fine, writes the website to the
       .microshopic folder in FOLDER.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let (command, folder) = match args.as_slice() {
        ["help" | "-h" | "--help"] => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [command @ ("check" | "build")] => (*command, PathBuf::from(".")),
        [command @ ("check" | "build"), folder] if !folder.starts_with('-') => {
            (*command, PathBuf::from(folder))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    run(&folder, command == "build").unwrap_or_else(|error| {
        let error = report::one_line(&error.to_string());
        eprintln!("Can't {command} the shop: {error}");
        ExitCode::from(2)
    })
}

fn run(folder: &Path, is_build: bool) -> io::Result<ExitCode> {
    if is_build {
        build::clean(folder)?;
    }
    let (report, shop) = check::check(folder)?;
    print!("{}", report.to_text(folder));
    if env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true") {
        let root = env::var_os("GITHUB_WORKSPACE").map(PathBuf::from);
        print!("{}", report.to_annotations(folder, root.as_deref()));
    }
    let Some(shop) = shop else {
        return Ok(ExitCode::FAILURE);
    };
    if is_build {
        let pages = build::build(folder, shop).or_else(|error| {
            // Half a website must not stay behind either.
            build::clean(folder)?;
            Err(error)
        })?;
        let pages = report::count(pages, "product page");
        println!("Built the shop with {pages}.");
    }
    Ok(ExitCode::SUCCESS)
}
