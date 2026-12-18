#![allow(dead_code, clippy::unwrap_used)] // Clippy only exempts #[test] functions.

use std::{
    fs,
    io::Cursor,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use image::{ImageFormat, RgbImage};

pub const SHOP: &str = "name = \"Mug shop\"\ncurrency = \"USD\"\n\n[shipping]\nUS = \"5.00\"\n";
pub const PRODUCT: &str = "+++\nname = \"Mug\"\nprice = \"24.00\"\n+++\n\nA mug.\n";

/// A picture with a red left half and a blue right half.
pub fn picture(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let pixels = RgbImage::from_fn(width, height, |x, _| {
        image::Rgb(if x < width / 2 {
            [255, 0, 0]
        } else {
            [0, 0, 255]
        })
    });
    let mut bytes = Cursor::new(Vec::new());
    pixels.write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

pub fn jpeg() -> Vec<u8> {
    picture(8, 8, ImageFormat::Jpeg)
}

pub struct TestShop(pub PathBuf);

impl TestShop {
    /// A valid shop with one product. `test` has to be unique.
    pub fn new(test: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        let _ = fs::remove_dir_all(&folder);
        let shop = Self(folder);
        shop.write("shop.toml", SHOP);
        shop.write("products/mug/product.md", PRODUCT);
        for page in ["about", "privacy", "terms"] {
            shop.write(&format!("pages/{page}.md"), "Text");
        }
        shop
    }

    pub fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub fn remove(&self, path: &str) {
        fs::remove_file(self.0.join(path)).unwrap();
    }

    pub fn command(&self) -> Command {
        self.run("check")
    }

    pub fn run(&self, name: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_microshopic"));
        command
            .arg(name)
            .current_dir(&self.0)
            .env_remove("GITHUB_ACTIONS")
            .env_remove("GITHUB_WORKSPACE");
        command
    }

    #[track_caller]
    pub fn assert_fine(&self) {
        let (code, text) = result(&self.command().output().unwrap());
        assert_eq!(code, 0, "{text}");
    }

    /// Expects exactly these problems, each as the three lines that people see.
    #[track_caller]
    pub fn assert_problems(&self, expected: &[[&str; 3]]) {
        let (code, text) = result(&self.command().output().unwrap());
        let mut blocks: Vec<&str> = text.split("\n\n").collect();
        blocks.pop(); // The summary.
        let expected: Vec<String> = expected
            .iter()
            .map(|[place, message, help]| format!("{place}\n  {message}\n  {help}"))
            .collect();
        assert_eq!(blocks, expected, "{text}");
        assert_eq!(code, 1);
    }
}

pub fn result(output: &Output) -> (i32, String) {
    let text = [output.stdout.as_slice(), output.stderr.as_slice()].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap(),
    )
}
