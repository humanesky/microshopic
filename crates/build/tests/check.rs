#![allow(clippy::unwrap_used)] // Clippy only exempts #[test] functions, not their helpers.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const SHOP: &str = "name = \"Mug shop\"\ncurrency = \"USD\"\n";
const PRODUCT: &str = "+++\nname = \"Mug\"\nprice = \"24.00\"\n+++\n\nA mug.\n";
const JPEG: &[u8] = b"\xFF\xD8\xFF\xE0 rest of the image";

struct TestShop(PathBuf);

impl TestShop {
    /// A valid shop with one product. `test` has to be unique.
    fn new(test: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        let _ = fs::remove_dir_all(&folder);
        let shop = Self(folder);
        shop.write("shop.toml", SHOP);
        shop.write("products/mug/product.md", PRODUCT);
        shop
    }

    fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn remove(&self, path: &str) {
        fs::remove_file(self.0.join(path)).unwrap();
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_microshopic"));
        command
            .arg("check")
            .current_dir(&self.0)
            .env_remove("GITHUB_ACTIONS")
            .env_remove("GITHUB_WORKSPACE");
        command
    }

    #[track_caller]
    fn assert_fine(&self) {
        let (code, text) = result(&self.command().output().unwrap());
        assert_eq!(code, 0, "{text}");
    }

    /// Expects exactly these problems, each as the three lines that people see.
    #[track_caller]
    fn assert_problems(&self, expected: &[[&str; 3]]) {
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

fn result(output: &Output) -> (i32, String) {
    let text = [output.stdout.as_slice(), output.stderr.as_slice()].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap(),
    )
}

#[test]
fn accepts_a_valid_shop() {
    let shop = TestShop::new("valid");
    shop.write("products/mug/main.jpg", JPEG);
    shop.write("products/mug/details/Handle 2.PNG", b"\x89PNG\r\n\x1a\n");
    shop.write("products/mug/.DS_Store", "x");
    shop.write("products/mug/notes.txt", "x");
    shop.write("products/README.md", "x");
    shop.write(
        "products/cup/product.md",
        format!("{PRODUCT}\n![Cup](<photos/my cup.jpg>)\n"),
    );
    shop.write("products/cup/photos/my cup.jpg", JPEG);

    let (code, text) = result(&shop.command().output().unwrap());
    assert_eq!(text, "Checked 2 products. Everything is fine.\n");
    assert_eq!(code, 0);
}

#[test]
fn reports_problems_from_every_file() {
    let shop = TestShop::new("every-file");
    shop.write("shop.toml", "name = Mug shop\ncurrency = \"JPY\"\n");
    shop.write("products/cup/product.md", PRODUCT.replace("24.00", "2400"));
    shop.write("products/cup/main.heic", "x");

    let (code, text) = result(&shop.command().output().unwrap());
    assert_eq!(
        text,
        "shop.toml, line 1
  The name must be in quotes
  Write it like this: name = \"Mug shop\"

products/cup/main.heic
  HEIC images can't be used
  Convert it to JPEG or PNG and upload that instead

products/mug/product.md, line 3
  The price must be a whole number, because this currency has no decimals
  Write it like this: price = \"24\"

Checked 2 products. Found 3 problems to fix.
"
    );
    assert_eq!(code, 1);
}

#[test]
fn reports_missing_files() {
    let shop = TestShop::new("missing-files");
    shop.remove("shop.toml");
    shop.remove("products/mug/product.md");
    shop.write("products/cup/Cup.md", PRODUCT);
    shop.write("products/cap/Product.md", PRODUCT);
    let missing = "This product has no product.md file";
    shop.assert_problems(&[
        [
            "shop.toml",
            "The shop.toml file is missing",
            "Add it with these two lines: name = \"My shop\" and currency = \"USD\"",
        ],
        ["products/cap", missing, "Rename Product.md to product.md"],
        ["products/cup", missing, "Rename Cup.md to product.md"],
        [
            "products/mug",
            missing,
            "Add a product.md file to this folder",
        ],
    ]);

    fs::remove_dir_all(shop.0.join("products")).unwrap();
    shop.write("shop.toml", SHOP);
    shop.assert_problems(&[[
        "products",
        "The products folder is missing",
        "Add your first product as products/blue-mug/product.md",
    ]]);
}

#[test]
fn an_unknown_currency_does_not_cause_price_problems() {
    let shop = TestShop::new("unknown-currency");
    shop.write("shop.toml", "name = \"Shop\"\ncurrency = \"BTC\"\n");
    shop.write("products/cup/product.md", PRODUCT.replace("24.00", "2400"));
    shop.assert_problems(&[[
        "shop.toml, line 2",
        "\"BTC\" is not a currency that Stripe supports",
        "Use a three-letter code in quotes, such as \"USD\", \"EUR\" or \"JPY\"",
    ]]);
}

#[test]
fn reports_loose_files() {
    let shop = TestShop::new("loose-files");
    shop.write("products/Green Mug.md", PRODUCT);
    shop.write("products/cup.markdown", PRODUCT);
    shop.write("products/photo.jpg", JPEG);
    shop.write("products/product.md", PRODUCT);
    let folder = "Each product needs its own folder";
    shop.assert_problems(&[
        [
            "products/Green Mug.md",
            folder,
            "Move this file to products/green-mug/product.md",
        ],
        [
            "products/cup.markdown",
            folder,
            "Move this file to products/cup/product.md",
        ],
        [
            "products/photo.jpg",
            "This image doesn't belong to a product",
            "Move it into the product's folder, next to product.md",
        ],
        [
            "products/product.md",
            folder,
            "Move this file to products/blue-mug/product.md",
        ],
    ]);
}

#[test]
fn reports_folder_names_that_do_not_work_as_addresses() {
    let shop = TestShop::new("folder-names");
    for folder in ["Blue Mug", "checkout", "mug--2", "青い"] {
        shop.write(&format!("products/{folder}/product.md"), PRODUCT);
    }
    let rule = "Folder names can only have lowercase letters a-z, numbers and single hyphens";
    shop.assert_problems(&[
        ["products/Blue Mug", rule, "Rename the folder to blue-mug"],
        [
            "products/checkout",
            "A product can't be called checkout, because the shop uses that address",
            "Rename the folder, for example to checkout-product",
        ],
        ["products/mug--2", rule, "Rename the folder to mug-2"],
        [
            "products/青い",
            rule,
            "Rename the folder, for example to blue-mug",
        ],
    ]);
}

#[test]
fn allows_twenty_products() {
    let shop = TestShop::new("product-limit");
    for number in 2..=20 {
        shop.write(&format!("products/mug-{number}/product.md"), PRODUCT);
    }
    shop.assert_fine();

    shop.write("products/mug-21/product.md", PRODUCT);
    shop.assert_problems(&[[
        "products",
        "There are 21 products, but a shop can have at most 20",
        "Remove 1 product folder",
    ]]);
}

#[test]
fn limits_images() {
    let shop = TestShop::new("image-limits");
    let limit = 5 * 1024 * 1024;
    let image = |size: usize| [JPEG, &vec![0; size - JPEG.len()]].concat();
    shop.write("products/mug/1.jpg", image(limit));
    for number in 2..=6 {
        shop.write(&format!("products/mug/{number}.jpg"), JPEG);
    }
    shop.assert_fine();

    shop.write("products/mug/1.jpg", image(limit + 1));
    shop.write("products/mug/more/7.jpg", b"\x89PNG\r\nxx");
    shop.assert_problems(&[
        [
            "products/mug/1.jpg",
            "This image is 5.1 MB, but the limit is 5 MB",
            "Make it smaller and upload it again. 2000 pixels on the long side is enough",
        ],
        [
            "products/mug/more/7.jpg",
            "This file isn't a real JPEG or PNG image",
            "Changing the ending of the file name doesn't convert an image. \
             Export it as JPEG or PNG and upload it again",
        ],
        [
            "products/mug",
            "This product has 7 images, but the most allowed is 6",
            "Remove 1 image",
        ],
    ]);
}

#[test]
fn reports_files_that_are_not_text() {
    let shop = TestShop::new("not-text");
    shop.write("products/mug/product.md", b"+++\nname = \"Caf\xE9\"\n+++\n");
    shop.assert_problems(&[[
        "products/mug/product.md",
        "This file isn't saved as UTF-8 text",
        "Save it again with the UTF-8 encoding",
    ]]);
}

#[test]
fn adds_annotations_on_github() {
    let shop = TestShop::new("annotations");
    shop.write("shop/shop.toml", SHOP);
    shop.write(
        "shop/products/mug/product.md",
        PRODUCT.replace("\"24.00\"", "100%"),
    );
    let output = shop
        .command()
        .arg("shop")
        .env("GITHUB_ACTIONS", "true")
        .env("GITHUB_WORKSPACE", &shop.0)
        .output()
        .unwrap();
    let (code, text) = result(&output);
    assert_eq!(code, 1);
    assert!(
        text.starts_with("shop/products/mug/product.md, line 3\n"),
        "{text}"
    );
    assert!(
        text.ends_with(
            "\n::error file=shop/products/mug/product.md,line=3::The price must be in quotes\
             %0AFor example: price = \"24.00\"\n"
        ),
        "{text}"
    );
}

#[test]
fn shop_files_cannot_inject_github_commands() {
    let shop = TestShop::new("injection");
    let status = "price = \"24.00\"\nstatus = \"x\\n::error::injected\"";
    shop.write(
        "products/mug/product.md",
        PRODUCT.replace("price = \"24.00\"", status),
    );
    let output = shop
        .command()
        .env("GITHUB_ACTIONS", "true")
        .output()
        .unwrap();
    let (code, text) = result(&output);
    assert_eq!(code, 1);
    let commands = text.lines().filter(|line| line.trim().starts_with("::"));
    assert_eq!(commands.count(), 1, "{text}");
}

#[cfg(unix)]
#[test]
fn unreadable_files_cannot_inject_github_commands() {
    let shop = TestShop::new("injection-in-errors");
    let link = shop.0.join("products/mug/x\n::warning::injected.jpg");
    std::os::unix::fs::symlink("missing", link).unwrap();
    let (code, text) = result(&shop.command().output().unwrap());
    assert_eq!(code, 2);
    assert_eq!(text.lines().count(), 1, "{text}");
}

#[test]
fn a_missing_folder_is_not_a_broken_shop() {
    let shop = TestShop::new("missing-folder");
    let (code, text) = result(&shop.command().arg("shpo").output().unwrap());
    assert_eq!(
        text,
        "Can't check the shop: there is no folder called shpo\n"
    );
    assert_eq!(code, 2);
}

#[test]
fn explains_wrong_usage() {
    let shop = TestShop::new("usage");
    for args in [&["--wrong"][..], &["a", "b"]] {
        let (code, text) = result(&shop.command().args(args).output().unwrap());
        assert_eq!(code, 2);
        assert!(text.starts_with("Usage: microshopic check"), "{text}");
    }
}

#[test]
fn the_example_shop_is_valid() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/shop");
    let shop = TestShop::new("example");
    let (code, text) = result(&shop.command().arg(example).output().unwrap());
    assert_eq!(code, 0, "{text}");
}
