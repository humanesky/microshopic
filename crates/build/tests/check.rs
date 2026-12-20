mod common;

use std::{fs, path::Path};

use common::{PRODUCT, SHOP, TestShop, jpeg, picture, result};
use image::ImageFormat;

#[test]
fn accepts_a_valid_shop() {
    let shop = TestShop::new("valid");
    shop.write("products/mug/main.jpg", jpeg());
    shop.write(
        "products/mug/details/Handle 2.PNG",
        picture(8, 8, ImageFormat::Png),
    );
    shop.write("products/mug/.DS_Store", "x");
    shop.write("products/mug/notes.txt", "x");
    shop.write("products/README.md", "x");
    shop.write(
        "products/cup/product.md",
        format!("{PRODUCT}\n![Cup](<photos/my cup.jpg>)\n"),
    );
    shop.write("products/cup/photos/my cup.jpg", jpeg());

    let (code, text) = result(&shop.command().output().unwrap());
    assert_eq!(text, "Checked 2 products. Everything is fine.\n");
    assert_eq!(code, 0);
}

#[test]
fn reports_problems_from_every_file() {
    let shop = TestShop::new("every-file");
    shop.write(
        "shop.toml",
        "name = Mug shop\ncurrency = \"JPY\"\n[shipping]\nUS = \"0\"\n",
    );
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
            "Add it with these lines: name = \"My shop\", currency = \"USD\", [shipping] and \
             OTHER = \"5.00\"",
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
    shop.write(
        "shop.toml",
        "name = \"Shop\"\ncurrency = \"BTC\"\n[shipping]\nUS = \"500\"\n",
    );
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
    shop.write("products/photo.jpg", jpeg());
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
    for folder in ["404", "Blue Mug", "checkout", "mug--2", "青い"] {
        shop.write(&format!("products/{folder}/product.md"), PRODUCT);
    }
    let rule = "Folder names can only have lowercase letters a-z, numbers and single hyphens";
    shop.assert_problems(&[
        [
            "products/404",
            "A product can't be called 404, because the shop uses that address",
            "Rename the folder, for example to 404-product",
        ],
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
    let image = |size: usize| {
        let mut bytes = jpeg();
        bytes.resize(size, 0);
        bytes
    };
    shop.write("products/mug/1.jpg", image(limit));
    for number in 2..=6 {
        shop.write(&format!("products/mug/{number}.jpg"), jpeg());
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
fn reports_images_that_cannot_be_opened() {
    let shop = TestShop::new("unusable-images");
    let mut damaged = picture(64, 64, ImageFormat::Png);
    damaged.truncate(60);
    shop.write("products/mug/damaged.png", damaged);
    // Only the header says how large the picture is.
    let mut huge = jpeg();
    let size = huge.windows(2).position(|bytes| bytes == [0xFF, 0xC0]);
    let size = size.unwrap() + 5;
    huge[size..size + 4].copy_from_slice(&[0x27, 0x10, 0x27, 0x10]);
    shop.write("products/mug/huge.jpg", huge);
    shop.write(
        "products/mug/tall.png",
        picture(2, 65_536, ImageFormat::Png),
    );
    shop.assert_problems(&[
        [
            "products/mug/damaged.png",
            "This image can't be opened",
            "It may be damaged or only partly uploaded. Export it again as JPEG or PNG and \
             upload it again",
        ],
        [
            "products/mug/huge.jpg",
            "This image is too large: 10000 x 10000 pixels",
            "Make it smaller and upload it again. 2000 pixels on the long side is enough",
        ],
        [
            "products/mug/tall.png",
            "This image is too large: 2 x 65536 pixels",
            "Make it smaller and upload it again. 2000 pixels on the long side is enough",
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
    for page in ["about", "privacy", "terms"] {
        shop.write(&format!("shop/pages/{page}.md"), "Text");
    }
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
fn the_template_is_valid() {
    let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../template");
    let shop = TestShop::new("template");
    let (code, text) = result(&shop.command().arg(template).output().unwrap());
    assert_eq!(code, 0, "{text}");
}

#[test]
fn explains_missing_pages() {
    let shop = TestShop::new("pages-missing");
    for page in ["about", "privacy", "terms"] {
        shop.remove(&format!("pages/{page}.md"));
    }
    fs::remove_dir(shop.0.join("pages")).unwrap();
    let message = "Every shop needs this page";
    shop.assert_problems(&[
        [
            "pages/about.md",
            message,
            "Add a file called about.md to the pages folder and write there who runs the shop and how \
             to contact you",
        ],
        [
            "pages/privacy.md",
            message,
            "Add a file called privacy.md to the pages folder and write there what you do with \
             customers' personal data",
        ],
        [
            "pages/terms.md",
            message,
            "Add a file called terms.md to the pages folder and write there your terms of sale, such as \
             delivery and returns",
        ],
    ]);
}

#[test]
fn explains_wrong_page_names() {
    let names = "Page names can only have letters a-z, numbers, hyphens and single underscores, \
                 and must end in .md";
    for (number, (file, message, help)) in [
        ("our story.md", names, "Rename the file to our_story.md"),
        ("faq.markdown", names, "Rename the file to faq.md"),
        (
            "cart.md",
            "A page can't be called cart, because the shop uses that address",
            "Rename the file, for example to cart_page.md",
        ),
        (
            "mug.md",
            "This page and a product both have the address /mug",
            "Rename this file or the folder products/mug",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let shop = TestShop::new(&format!("page-names-{number}"));
        shop.write(&format!("pages/{file}"), "Text");
        shop.assert_problems(&[[&format!("pages/{file}"), message, help]]);
    }
}

#[test]
fn explains_pages_with_the_same_address() {
    let shop = TestShop::new("page-addresses");
    shop.write("pages/our-story.md", "Text");
    shop.write("pages/our_story.md", "Text");
    shop.write("products/about/product.md", PRODUCT);
    shop.assert_problems(&[
        [
            "pages/about.md",
            "This page and a product both have the address /about",
            "Rename the folder products/about, because every shop needs this page",
        ],
        [
            "pages/our_story.md",
            "Two pages have the address /our-story",
            "Rename or remove one of the files",
        ],
    ]);
}

#[test]
fn checks_the_content_of_pages() {
    let shop = TestShop::new("page-content");
    shop.write("pages/about.md", "# Us\n\n![Me](me.jpg)\n");
    shop.write("pages/more/faq.md", "Text");
    shop.write("pages/terms.md", "");
    shop.write("pages/us.jpg", b"not a picture");
    let (code, text) = result(&shop.command().output().unwrap());
    assert_eq!(code, 1);
    for expected in [
        "pages/about.md, line 3\n  There is no image called \"me.jpg\" in the pages folder\n",
        "pages/more\n  The pages folder can't have other folders in it\n",
        "pages/terms.md, line 1\n  This page is empty\n",
        "pages/us.jpg\n",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

fn with_theme(test: &str, name: &str) -> TestShop {
    let shop = TestShop::new(test);
    shop.write("shop.toml", format!("theme = \"{name}\"\n{SHOP}"));
    shop
}

#[test]
fn finds_themes() {
    // Works without a file, also for shops that deleted theirs.
    with_theme("theme-default", "default").assert_fine();

    let shop = with_theme("theme-custom", "_custom");
    shop.write("themes/_custom.tokens.json", "{}");
    shop.assert_fine();

    let shop = with_theme("theme-formerly-built-in", "paper");
    shop.assert_problems(&[[
        "shop.toml, line 1",
        "There is no theme called \"paper\"",
        "This theme is no longer built in. Copy \
         https://github.com/humanesky/microshopic/blob/v0.3.0/crates/core/themes/paper.tokens.json \
         to themes/paper.tokens.json",
    ]]);

    let shop = with_theme("theme-missing", "ink");
    shop.assert_problems(&[[
        "shop.toml, line 1",
        "There is no theme called \"ink\"",
        "Add themes/ink.tokens.json, or use one of these: default",
    ]]);
    shop.write("themes/_custom.tokens.json", "{}");
    shop.assert_problems(&[[
        "shop.toml, line 1",
        "There is no theme called \"ink\"",
        "Add themes/ink.tokens.json, or use one of these: _custom, default",
    ]]);
    shop.write("themes/Ink.json", "{}");
    shop.assert_problems(&[[
        "shop.toml, line 1",
        "There is no theme called \"ink\"",
        "Rename themes/Ink.json to themes/ink.tokens.json",
    ]]);

    let shop = with_theme("theme-own", "paper");
    shop.write("themes/paper.tokens.json", "{\n\"color\": 5\n}");
    shop.assert_problems(&[[
        "themes/paper.tokens.json, line 2",
        "color must be a group in curly brackets",
        "Put { before it and } after it",
    ]]);
    shop.write("themes/paper.tokens.json", b"\xFF");
    shop.assert_problems(&[[
        "themes/paper.tokens.json",
        "This file isn't saved as UTF-8 text",
        "Save it again with the UTF-8 encoding",
    ]]);
}

#[test]
fn warnings_do_not_stop_the_build() {
    let shop = with_theme("theme-warning", "pale");
    shop.write(
        "themes/pale.tokens.json",
        "{ \"color\": {\n\"text\": { \"$value\": \"#aaaaaa\" },\n\"link\": { \"$value\": \"#000000\" } } }",
    );
    let (code, text) = result(
        &shop
            .command()
            .env("GITHUB_ACTIONS", "true")
            .output()
            .unwrap(),
    );
    assert_eq!(code, 0);
    assert_eq!(
        text,
        "themes/pale.tokens.json, line 2 (warning)
  color.text is hard to see on color.background: the contrast is 2.3
  Make one of them darker or lighter, until the contrast is at least 4.5

Checked 1 product. The shop can be built, with 1 warning.
::warning file=themes/pale.tokens.json,line=2::color.text is hard to see on color.background: the contrast is 2.3%0AMake one of them darker or lighter, until the contrast is at least 4.5
"
    );
}

#[test]
fn warns_about_a_theme_that_is_not_used() {
    for (file, help) in [
        (
            "mine",
            "Add this line to shop.toml, above [shipping]: theme = \"mine\"",
        ),
        (
            "My Theme",
            "Rename it to my-theme.tokens.json, and add this line to shop.toml, above \
             [shipping]: theme = \"my-theme\"",
        ),
    ] {
        let shop = TestShop::new("theme-unused");
        shop.write(&format!("themes/{file}.tokens.json"), "{}");
        let (code, text) = result(&shop.command().output().unwrap());
        assert_eq!(code, 0);
        let expected = format!(
            "themes/{file}.tokens.json (warning)\n  The shop doesn't use this theme\n  {help}\n"
        );
        assert!(text.starts_with(&expected), "{text}");
    }
}

#[test]
fn a_shop_without_a_theme_line_uses_its_own_default() {
    let shop = TestShop::new("theme-own-default");
    shop.write("themes/mine.tokens.json", "{}");
    shop.write("themes/default.tokens.json", "{\n\"color\": 5\n}");
    shop.assert_problems(&[[
        "themes/default.tokens.json, line 2",
        "color must be a group in curly brackets",
        "Put { before it and } after it",
    ]]);
}

#[test]
fn a_broken_theme_line_is_not_asked_for_twice() {
    let shop = with_theme("theme-broken", "Paper");
    shop.write("themes/paper.tokens.json", "{}");
    shop.assert_problems(&[[
        "shop.toml, line 1",
        "The theme must be a name with only a-z, 0-9 and hyphens",
        "Write it like this: theme = \"paper\"",
    ]]);
}

#[test]
fn checks_the_logo() {
    let png = picture(8, 8, ImageFormat::Png);
    let shop = TestShop::new("logo");
    shop.write("logo.png", &png);
    // Only the first one is used, so the original can stay next to it.
    shop.write("logo.svg", "<svg/>");
    shop.write("shop.toml", format!("show-shop-name = false\n{SHOP}"));
    shop.assert_fine();

    let not_real = [
        "This file isn't a real JPEG or PNG image",
        "Changing the ending of the file name doesn't convert an image. Export it as JPEG or PNG \
         and upload it again",
    ];
    let name = "The logo must be called logo.png or logo.jpg";
    for (file, content, message, help) in [
        ("logo.png", b"<svg/>".as_slice(), not_real[0], not_real[1]),
        (
            "logo.svg",
            b"<svg/>",
            "SVG images can't be used",
            "Convert it to JPEG or PNG and upload that instead",
        ),
        ("Logo.PNG", &png, name, "Rename this file to logo.png"),
        ("logo.jpeg", &jpeg(), name, "Rename this file to logo.jpg"),
    ] {
        let shop = TestShop::new("logo-problems");
        // The missing logo isn't reported too.
        shop.write("shop.toml", format!("show-shop-name = false\n{SHOP}"));
        shop.write(file, content);
        shop.assert_problems(&[[file, message, help]]);
    }
}

#[test]
fn a_hidden_name_needs_a_logo() {
    let shop = TestShop::new("no-logo");
    let problem = [
        "shop.toml, line 1",
        "The name can't be hidden, because the shop has no logo",
        "Upload the logo as logo.png, next to shop.toml, or remove this line",
    ];
    shop.write("shop.toml", format!("show-shop-name = false\n{SHOP}"));
    shop.assert_problems(&[problem]);
}
