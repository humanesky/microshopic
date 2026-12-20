#![allow(clippy::unwrap_used)] // Clippy only exempts #[test] functions, not their helpers.

mod common;

use std::{fs, io::Cursor};

use common::{PRODUCT, SHOP, TestShop, jpeg, picture, result};
use image::{GenericImageView, ImageFormat, Rgba, RgbaImage};

impl TestShop {
    #[track_caller]
    fn build(&self) {
        let (code, text) = result(&self.run("build").output().unwrap());
        assert_eq!(code, 0, "{text}");
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(".microshopic").join(path)).unwrap()
    }

    fn exists(&self, path: &str) -> bool {
        self.0.join(".microshopic").join(path).exists()
    }

    /// The bytes of every size of the first picture on a page, smallest first.
    fn first_picture(&self, page: &str) -> Vec<Vec<u8>> {
        let page = self.read(page);
        let sources = between(&page, "srcset=\"", "\"");
        sources
            .split(", ")
            .map(|source| {
                let url = source.split(' ').next().unwrap();
                fs::read(
                    self.0
                        .join(".microshopic/site")
                        .join(url.trim_start_matches('/')),
                )
                .unwrap()
            })
            .collect()
    }
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let rest = text.split_once(start).unwrap().1;
    rest.split_once(end).unwrap().0
}

#[track_caller]
fn assert_in_order(text: &str, parts: &[&str]) {
    let mut rest = text;
    for part in parts {
        let found = rest.split_once(part);
        assert!(found.is_some(), "no {part} in {rest}");
        rest = found.unwrap().1;
    }
}

fn product(name: &str, settings: &str) -> String {
    format!("+++\nname = \"{name}\"\nprice = \"24.00\"\n{settings}\n+++\n")
}

#[test]
fn builds_pages_and_the_catalog() {
    let shop = TestShop::new("build");
    shop.write("products/mug/product.md", product("Mug", ""));
    shop.write("products/cup/product.md", product("Cup", "order = 2"));
    shop.write(
        "products/bowl/product.md",
        product("Bowl", "order = 1\nstatus = \"sold\""),
    );
    shop.write(
        "products/plate/product.md",
        product("Plate", "status = \"hidden\""),
    );
    shop.write("products/plate/secret.jpg", jpeg());

    let (code, text) = result(&shop.run("build").output().unwrap());
    assert_eq!(
        text,
        "Checked 4 products. Everything is fine.\nBuilt the shop with 3 product pages.\n"
    );
    assert_eq!(code, 0);

    let index = shop.read("site/index.html");
    assert_in_order(
        &index,
        &["/bowl", "Bowl", "24.00 USD", "Sold", "/cup", "/mug"],
    );
    assert!(!index.contains("Plate"));
    assert!(shop.read("site/bowl.html").contains("Sold"));
    assert!(!shop.exists("site/plate.html"));
    assert!(shop.exists("site/404.html"));
    let assets = fs::read_dir(shop.0.join(".microshopic/site/_shop")).unwrap();
    assert_eq!(
        assets.count(),
        4,
        "only the style and three scripts, not the hidden picture"
    );
    assert_eq!(
        shop.read("site/catalog.json"),
        r#"{"currency":"USD","products":{"cup":{"image":null,"name":"Cup","price":2400},"mug":{"image":null,"name":"Mug","price":2400}},"shipping":{"US":500},"tax":"included"}"#
    );
}

#[test]
fn only_products_for_sale_can_be_bought() {
    let shop = TestShop::new("build-cart");
    shop.write(
        "products/cup/product.md",
        product("Cup", "status = \"sold\""),
    );
    shop.write("products/mug/main.jpg", jpeg());
    shop.build();

    let cart = shop.read("site/cart.html");
    assert!(
        cart.contains("name=\"item-mug\"") && !cart.contains("cup"),
        "{cart}"
    );
    assert!(shop.read("site/mug.html").contains("Add to cart"));
    assert!(!shop.read("site/cup.html").contains("Add to cart"));
    let image = between(&shop.read("site/catalog.json"), "\"image\":\"", "\"").to_owned();
    assert!(shop.exists(&format!("site{image}")));
}

#[test]
fn lists_the_countries_the_shop_ships_to() {
    let shop = TestShop::new("build-countries");
    let countries = |shipping: &str| {
        let shop_file = SHOP.replace("US = \"5.00\"", shipping);
        shop.write("shop.toml", shop_file);
        shop.build();
        let cart = shop.read("site/cart.html");
        between(&cart, "required>", "</select>").to_owned()
    };
    assert_eq!(
        countries("US = \"5.00\""),
        r#"<option value="US" data-price="500">United States (5.00 USD)</option>"#
    );
    assert_in_order(
        &countries("US = \"5.00\"\nCA = \"0\""),
        &[
            "Choose a country",
            "Canada (0.00 USD)",
            "United States (5.00 USD)",
        ],
    );
    let everywhere = countries("US = \"5.00\"\nOTHER = \"9.00\"");
    assert_eq!(everywhere.matches("<option").count(), 238);
    assert!(everywhere.contains(r#"value="JP" data-price="900">Japan<"#));
}

#[test]
fn the_cart_says_when_tax_is_added() {
    let shop = TestShop::new("cart-tax");
    shop.build();
    assert!(!shop.read("site/cart.html").contains("tax"));

    shop.write(
        "shop.toml",
        SHOP.replace("[shipping]", "tax = \"added\"\n[shipping]"),
    );
    shop.build();
    let cart = shop.read("site/cart.html");
    assert_in_order(&cart, &["Total with shipping", " plus tax", "Tax depends"]);
    assert!(shop.read("site/catalog.json").contains(r#""tax":"added""#));
}

#[test]
fn shows_every_image_in_the_gallery() {
    let shop = TestShop::new("build-gallery");
    shop.write(
        "products/mug/product.md",
        "+++\nname = \"Mug\"\nprice = \"24.00\"\n+++\n![Its size](chart.jpg)",
    );
    for image in ["a.jpg", "chart.jpg", "main.jpg", "more/My photo.JPG"] {
        shop.write(&format!("products/mug/{image}"), jpeg());
    }
    shop.build();
    let page = shop.read("site/mug.html");
    let alts: Vec<&str> = page
        .split("alt=\"")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect();
    assert_eq!(
        alts,
        [
            "Mug - main",
            "Mug - a",
            "Mug - chart",
            "Mug - My photo",
            "Its size"
        ]
    );
    assert!(shop.read("site/index.html").contains("alt=\"Mug - main\""));
}

#[test]
fn escapes_text_from_shop_files() {
    let shop = TestShop::new("build-escaping");
    shop.write("shop.toml", SHOP.replace("Mug shop", "<b>Shop</b>"));
    shop.write(
        "products/mug/product.md",
        PRODUCT.replace("\"Mug\"", "'\"><script>x</script>'"),
    );
    shop.write("products/mug/\"><script>.jpg", jpeg());
    shop.build();
    for page in [
        "site/index.html",
        "site/mug.html",
        "site/404.html",
        "site/cart.html",
    ] {
        let page = shop.read(page);
        assert!(
            !page.contains("<script>") && !page.contains("<b>"),
            "{page}"
        );
    }
}

#[test]
fn makes_smaller_sizes_but_never_larger_ones() {
    let shop = TestShop::new("build-sizes");
    for (width, expected) in [
        (2000, vec![(400, 200), (800, 400), (1600, 800)]),
        (600, vec![(400, 200), (600, 300)]),
        (400, vec![(400, 200)]),
        (100, vec![(100, 50)]),
        (2, vec![(2, 1)]),
    ] {
        shop.write(
            "products/mug/main.png",
            picture(width, width / 2, ImageFormat::Png),
        );
        shop.build();
        let sizes: Vec<(u32, u32)> = shop
            .first_picture("site/mug.html")
            .iter()
            .map(|bytes| {
                assert_eq!(image::guess_format(bytes).unwrap(), ImageFormat::Jpeg);
                image::load_from_memory(bytes).unwrap().dimensions()
            })
            .collect();
        assert_eq!(sizes, expected, "{width}");
    }
}

#[test]
fn turns_photos_and_removes_their_metadata() {
    // Stored on its side, with "turn it 90 degrees clockwise", as phones do.
    let exif =
        b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0 the location";
    let mut photo = picture(80, 40, ImageFormat::Jpeg);
    let length = u16::try_from(exif.len() + 2).unwrap().to_be_bytes();
    let segment = [&[0xFF, 0xE1], &length[..], exif].concat();
    photo.splice(2..2, segment);

    let shop = TestShop::new("build-metadata");
    shop.write("products/mug/main.jpg", photo);
    shop.build();
    let pictures = shop.first_picture("site/mug.html");
    let bytes = &pictures[0];
    for metadata in [&b"Exif"[..], b"location"] {
        assert!(!bytes.windows(metadata.len()).any(|part| part == metadata));
    }
    let picture = image::load_from_memory(bytes).unwrap();
    assert_eq!(picture.dimensions(), (40, 80));
    let (top, bottom) = (picture.get_pixel(20, 10), picture.get_pixel(20, 70));
    assert!(top[0] > 200 && top[2] < 50, "red is at the top: {top:?}");
    assert!(
        bottom[2] > 200 && bottom[0] < 50,
        "blue is at the bottom: {bottom:?}"
    );
}

#[test]
fn transparent_parts_become_white() {
    let shop = TestShop::new("build-transparent");
    let path = shop.0.join("products/mug/main.png");
    RgbaImage::from_pixel(16, 16, Rgba([0, 0, 0, 0]))
        .save(path)
        .unwrap();
    shop.build();
    let pictures = shop.first_picture("site/mug.html");
    let picture = image::load_from_memory(&pictures[0]).unwrap();
    assert!(picture.get_pixel(8, 8)[0] > 250);
}

#[test]
fn a_broken_shop_leaves_nothing_to_deploy() {
    let shop = TestShop::new("build-broken");
    shop.build();
    assert!(shop.exists("site/index.html"));

    shop.write(
        "products/mug/product.md",
        PRODUCT.replace("\"24.00\"", "24,00"),
    );
    let (code, text) = result(&shop.run("build").output().unwrap());
    assert_eq!(code, 1);
    assert!(text.ends_with("Found 1 problem to fix.\n"), "{text}");
    assert!(!shop.exists(""));
}

#[test]
fn checking_does_not_write_anything() {
    let shop = TestShop::new("check-only");
    shop.assert_fine();
    assert!(!shop.exists(""));
}

#[test]
fn builds_pages_with_links_in_the_menu() {
    let shop = TestShop::new("build-pages");
    shop.write("pages/Shipping_and_returns.md", "Hi ![Us](us.jpg)");
    shop.write("pages/FAQ.md", "# Questions");
    shop.write("pages/README.md", "Notes");
    shop.write("pages/us.jpg", jpeg());
    shop.build();

    let menu = "<li><a href=\"/about\">About</a></li>\
        <li><a href=\"/privacy\">Privacy</a></li>\
        <li><a href=\"/terms\">Terms</a></li>\
        <li><a href=\"/faq\">FAQ</a></li>\
        <li><a href=\"/shipping-and-returns\">Shipping\u{a0}and\u{a0}returns</a></li>";
    for page in ["index", "mug", "cart", "404", "about"] {
        let html = shop.read(&format!("site/{page}.html"));
        assert!(html.contains(menu), "{html}");
    }
    assert!(!shop.exists("site/readme.html"));
    assert!(shop.read("site/faq.html").contains("<h1>Questions</h1>"));
    let html = shop.read("site/shipping-and-returns.html");
    assert!(
        html.contains("<h1>Shipping\u{a0}and\u{a0}returns</h1>"),
        "{html}"
    );
    let image = between(between(&html, "<img", ">"), "src=\"/_shop/", "\"").to_owned();
    assert!(html.contains("alt=\"Us\""), "{html}");
    assert!(
        image.ends_with(".jpg") && shop.exists(&format!("site/_shop/{image}")),
        "{image}"
    );
}

const THEME: &str = r##"{
  "$extensions": { "microshopic": { "importFonts": [
    { "name": "Fraunces", "url": "https://fonts.googleapis.com/css2?family=Fraunces:wght@600&display=swap" }
  ] } },
  "color": { "background": { "$value": "#fffaf0" } },
  "font": { "heading": { "$value": ["Fraunces", "serif"] } }
}"##;

#[test]
fn uses_the_theme_and_loads_only_its_fonts() {
    let shop = TestShop::new("build-theme");
    shop.build();
    let plain = shop.read("site/index.html");
    let style = |page: &str| {
        shop.read(&format!(
            "site{}",
            between(page, "stylesheet\" href=\"", "\"")
        ))
    };
    assert!(style(&plain).contains("--color-background: #ffffff;"));
    assert!(!shop.read("site/_headers").contains("fonts."));

    shop.write("shop.toml", format!("theme = \"warm\"\n{SHOP}"));
    shop.write("themes/warm.tokens.json", THEME);
    shop.build();
    for page in ["index", "mug", "cart", "about", "404"] {
        let page = shop.read(&format!("site/{page}.html"));
        assert_in_order(
            &page,
            &[
                "<link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin>",
                "href=\"https://fonts.googleapis.com/css2?family=Fraunces:wght@600&amp;display=swap\"",
                "href=\"/_shop/",
            ],
        );
    }
    let headers = shop.read("site/_headers");
    assert!(
        headers.contains(
            "style-src 'self' https://fonts.googleapis.com; font-src https://fonts.gstatic.com; base-uri"
        ),
        "{headers}"
    );
}

#[test]
fn the_style_uses_only_settings_that_themes_have() {
    let shop = TestShop::new("build-style");
    shop.build();
    let page = shop.read("site/index.html");
    let style = shop.read(&format!(
        "site{}",
        between(&page, "stylesheet\" href=\"", "\"")
    ));
    let used = style.split("var(").skip(1);
    let mut used: Vec<&str> = used.map(|rest| rest.split(')').next().unwrap()).collect();
    used.sort_unstable();
    used.dedup();
    let (root, _) = style.split_once('}').unwrap();
    let mut set: Vec<&str> = root
        .lines()
        .filter_map(|line| {
            line.trim()
                .starts_with("--")
                .then(|| line.trim().split(':').next())?
        })
        .collect();
    set.sort_unstable();
    assert_eq!(used, set);
}

#[test]
fn shows_the_logo_before_the_name() {
    let shop = TestShop::new("logo-build");
    shop.build();
    assert!(!shop.read("site/index.html").contains("<img"));
    assert!(!shop.read("site/index.html").contains("has-logo"));

    // Left half red, right half transparent, with white as its invisible color.
    let pixels = RgbaImage::from_fn(1000, 400, |x, _| {
        Rgba(if x < 500 {
            [200, 0, 0, 255]
        } else {
            [255, 255, 255, 0]
        })
    });
    let mut bytes = Cursor::new(Vec::new());
    pixels.write_to(&mut bytes, ImageFormat::Png).unwrap();
    shop.write("logo.png", bytes.into_inner());
    shop.build();
    for page in ["index", "cart", "mug", "about", "404", "thank-you"] {
        let page = shop.read(&format!("site/{page}.html"));
        let header = between(&page, "<header class=\"has-logo\">", "</header>");
        assert_in_order(
            header,
            &[
                "<img src=\"/_shop/",
                "width=\"120\" height=\"48\" alt=\"\"",
                "Mug shop",
                "<nav>",
            ],
        );
    }

    let index = shop.read("site/index.html");
    let url = between(&index, "<img src=\"", "\"");
    let file = shop
        .0
        .join(".microshopic/site")
        .join(url.trim_start_matches('/'));
    let logo = image::open(file).unwrap().to_rgba8();
    assert_eq!(logo.dimensions(), (360, 144));
    assert_eq!(logo.get_pixel(10, 70).0, [200, 0, 0, 255]);
    assert_eq!(logo.get_pixel(350, 70).0[3], 0);
    // The invisible white doesn't make the edge lighter.
    for pixel in logo.pixels().filter(|pixel| pixel.0[3] > 40) {
        assert!(pixel.0[1] < 8, "{pixel:?}");
    }

    shop.write("shop.toml", format!("show-shop-name = false\n{SHOP}"));
    shop.build();
    for page in ["index", "mug"] {
        let page = shop.read(&format!("site/{page}.html"));
        let header = between(&page, "<header class=\"has-logo\">", "<nav>");
        assert_eq!(header.matches("Mug shop").count(), 1);
        assert_in_order(header, &["<img", "alt=\"Mug shop\""]);
    }
}

#[test]
fn a_small_logo_is_not_enlarged() {
    let shop = TestShop::new("small-logo");
    shop.write("logo.jpg", picture(20, 10, ImageFormat::Jpeg));
    shop.build();
    let index = shop.read("site/index.html");
    assert!(index.contains("width=\"20\" height=\"10\""), "{index}");
}

#[test]
fn the_footer_links_to_the_homepage() {
    let shop = TestShop::new("footer");
    shop.build();
    let made_with = "Made with <a href=\"https://microshopic.com\">microshopic.com</a>";
    for page in ["index", "mug", "cart", "about", "thank-you", "404"] {
        let page = shop.read(&format!("site/{page}.html"));
        let footer = between(&page, "<footer>", "</footer>");
        assert_eq!(footer, format!("<span>{made_with}</span>"));
    }

    shop.write(
        "shop.toml",
        format!("homepage = \"https://www.example.com/me/?a=1&b=2\"\n{SHOP}"),
    );
    shop.build();
    let page = shop.read("site/mug.html");
    let footer = between(&page, "<footer>", "</footer>");
    let link = "<a href=\"https://www.example.com/me/?a=1&amp;b=2\">example.com/me</a>";
    assert_in_order(footer, &[link, made_with]);
}

#[test]
fn other_websites_can_embed_the_shop() {
    let shop = TestShop::new("embed");
    shop.build();
    let headers = shop.read("site/_headers");
    assert!(!headers.contains("frame-ancestors"), "{headers}");
    for page in ["index", "mug", "about"] {
        let page = shop.read(&format!("site/{page}.html"));
        let head = between(&page, "<head>", "</head>");
        let script = between(head, "<script src=\"", "\"");
        assert!(shop.read(&format!("site{script}")).contains("embed"));
        assert!(page.contains("target=\"_blank\" rel=\"noopener\">Open shop</a>"));
    }
}
