use maud::{DOCTYPE, Html, html};
use microshopic_core::{
    Country, FontImport, MAX_QUANTITY, OTHER, Shop, Status, Tax, render_description, render_page,
};

use crate::{
    build::{Image, ListedProduct, LogoImage},
    check_pages::CheckedPage,
};

/// How wide pictures are shown, so browsers can choose the right size. Matches `style.css`.
const IN_GRID: &str = "(min-width: 72rem) 22rem, (min-width: 48rem) 33vw, 50vw";
const IN_CART: &str = "5rem";
const ON_PAGE: &str = "(min-width: 72rem) 42rem, (min-width: 48rem) 60vw, 100vw";

/// What every page needs.
pub struct Context<'a> {
    pub shop: &'a Shop,
    pub logo: Option<&'a LogoImage>,
    /// Address of the stylesheet.
    pub style: &'a str,
    /// Web fonts that the theme loads.
    pub fonts: &'a [FontImport],
    /// Address of the script for the cart.
    pub cart_script: &'a str,
    /// Address of the script for showing the shop inside other websites.
    pub embed_script: &'a str,
    /// Address of the script for the menu.
    pub menu_script: &'a str,
    /// Pages to link to in the menu.
    pub pages: &'a [CheckedPage],
}

/// The page that lists all products.
pub fn shop(context: &Context, products: &[ListedProduct]) -> String {
    let name = &context.shop.name;
    let content = html! {
        @if products.is_empty() {
            p { "There is nothing here yet." }
        } @else {
            ul.products {
                @for (index, product) in products.iter().enumerate() {
                    li { (card(context, product, index >= 4)) }
                }
            }
        }
    };
    layout(
        context,
        name,
        &html! { h1.shop-name { span { (brand(context)) } } },
        &content,
        &html! {},
    )
}

fn card(context: &Context, listed: &ListedProduct, is_lazy: bool) -> Html {
    let product = &listed.checked.product;
    html! {
        a.card href={ "/" (listed.checked.sku) } {
            div.frame {
                @if let Some(main) = listed.images.first() {
                    (picture(main, &gallery_alt(&product.name, main), IN_GRID, is_lazy))
                }
            }
            h2 { (product.name) }
            (price(context, listed))
        }
    }
}

pub fn product(context: &Context, listed: &ListedProduct) -> String {
    let product = &listed.checked.product;
    let description = render_description(&product.description, |path, alt| {
        find_picture(&listed.images, path, alt)
    });
    let content = html! {
        article.product {
            div.gallery {
                @for (index, image) in listed.images.iter().enumerate() {
                    (picture(image, &gallery_alt(&product.name, image), ON_PAGE, index > 0))
                }
            }
            div.details {
                h1 { (product.name) }
                (price(context, listed))
                @if product.status == Status::Available {
                    form action="/cart" {
                        button.button name="add" value=(listed.checked.sku) { "Add to cart" }
                    }
                }
                div.description { (Html::from_already_escaped(description)) }
            }
        }
    };
    let title = format!("{} - {}", product.name, context.shop.name);
    layout(context, &title, &home_link(context), &content, &html! {})
}

/// The cart is a form with every product that's for sale. Its script shows only what the customer
/// has added. Without the script, it works as an order form.
pub fn cart(context: &Context, products: &[ListedProduct]) -> String {
    let currency = context.shop.currency;
    let for_sale = products
        .iter()
        .filter(|listed| listed.checked.product.status == Status::Available);
    let content = html! {
        h1 { "Your cart" }
        p #changed .notice {
            "Something in the shop has changed since you filled your cart. Please check it and try again."
        }
        p #failed .notice {
            "The payment page can't be opened right now. You haven't been charged. Please try again later."
        }
        p.empty { "Your cart is empty. " a href="/" { "See all products" } }
        form.cart action="/checkout" method="post" data-currency=(currency.code())
            data-divisor=(currency.divisor()) data-decimals=(currency.decimals()) {
            ul.items {
                @for listed in for_sale {
                    (cart_item(context, listed))
                }
            }
            p.note { "To remove a product, set its quantity to 0." }
            p.country {
                label for="country" { "Ship to" }
                (country_list(context))
            }
            p.total hidden {
                "Total with shipping: " output name="total" {}
                @if context.shop.tax == Tax::Added { " plus tax" }
            }
            button.button { "Check out" }
            @if context.shop.tax == Tax::Added {
                p.note { "Tax depends on your address. You'll see it before you pay." }
            }
            p.note { "You'll enter your address and pay on Stripe's secure page." }
        }
    };
    let title = format!("Your cart - {}", context.shop.name);
    let script = html! { script src=(context.cart_script) {} };
    layout(context, &title, &home_link(context), &content, &script)
}

fn cart_item(context: &Context, listed: &ListedProduct) -> Html {
    let product = &listed.checked.product;
    let sku = &listed.checked.sku;
    html! {
        li.item data-sku=(sku) data-price=(product.price) {
            div.frame {
                @if let Some(main) = listed.images.first() {
                    (picture(main, "", IN_CART, true))
                }
            }
            div.about {
                a href={ "/" (sku) } { (product.name) }
                (price(context, listed))
            }
            label {
                span.label { "Quantity" span.hidden { " of " (product.name) } }
                input type="number" name={ "item-" (sku) } value="0" min="0" max=(MAX_QUANTITY)
                    autocomplete="off";
            }
        }
    }
}

fn country_list(context: &Context) -> Html {
    let shipping = &context.shop.shipping;
    let mut countries: Vec<(Country, u64)> = Country::all()
        .filter_map(|country| Some((country, shipping.price(country)?)))
        .collect();
    countries.sort_by_key(|(country, _)| country.name());
    let is_only_one = countries.len() == 1;
    html! {
        select #country name="country" required {
            @if !is_only_one { option value="" { "Choose a country" } }
            @for (country, price) in countries {
                option value=(country.code()) data-price=(price) {
                    (country.name())
                    // With hundreds of countries, the price is easier to find in the total.
                    @if !shipping.prices.contains_key(OTHER) {
                        " (" (context.shop.currency.format(price)) ")"
                    }
                }
            }
        }
    }
}

/// Where Stripe sends customers after they pay. The script empties the cart.
pub fn thank_you(context: &Context) -> String {
    let content = html! {
        h1 { "Thank you for your order" }
        p { "Your payment went through. " a href="/" { "Back to the shop" } }
    };
    let title = format!("Thank you - {}", context.shop.name);
    let script = html! { script src=(context.cart_script) data-empty-cart {} };
    layout(context, &title, &home_link(context), &content, &script)
}

/// A page such as "About".
pub fn text(context: &Context, page: &CheckedPage, images: &[Image]) -> String {
    let content = render_page(&page.markdown, &page.title, |path, alt| {
        find_picture(images, path, alt)
    });
    let content = html! { div.text { (Html::from_already_escaped(content)) } };
    let title = format!("{} - {}", page.title, context.shop.name);
    layout(context, &title, &home_link(context), &content, &html! {})
}

/// The HTML for an image in a text.
fn find_picture(images: &[Image], path: &str, alt: &str) -> String {
    let image = images.iter().find(|image| image.path == path);
    image.map_or_else(String::new, |image| {
        picture(image, alt, ON_PAGE, true).into_string()
    })
}

pub fn not_found(context: &Context) -> String {
    let content = html! {
        h1 { "Page not found" }
        p { a href="/" { "See all products" } }
    };
    let title = format!("Page not found - {}", context.shop.name);
    layout(context, &title, &home_link(context), &content, &html! {})
}

fn home_link(context: &Context) -> Html {
    html! { p.shop-name { a href="/" { (brand(context)) } } }
}

/// The logo and the name of the shop.
fn brand(context: &Context) -> Html {
    let name = &context.shop.name;
    // Without a logo, the name always shows. The check makes sure of this too.
    let shows_name = context.shop.name_hidden_at.is_none() || context.logo.is_none();
    html! {
        @if let Some(logo) = context.logo {
            // Screen readers would read the name twice if it's also next to the logo.
            img src=(logo.url) width=(logo.width) height=(logo.height)
                alt=(if shows_name { "" } else { name });
        }
        @if shows_name { span { (name) } }
    }
}

fn price(context: &Context, listed: &ListedProduct) -> Html {
    let product = &listed.checked.product;
    html! {
        p.price {
            (context.shop.currency.format(product.price))
            @if product.status == Status::Sold { " " span.sold { "Sold" } }
        }
    }
}

/// `<product name> - <image filename>`, without the extension.
fn gallery_alt(product: &str, image: &Image) -> String {
    let file = image.path.rsplit('/').next().unwrap_or_default();
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    format!("{product} - {stem}")
}

fn picture(image: &Image, alt: &str, sizes: &str, is_lazy: bool) -> Html {
    let sources: Vec<String> = image
        .sizes
        .iter()
        .map(|size| format!("{} {}w", size.url, size.width))
        .collect();
    html! {
        @if let Some(largest) = image.sizes.last() {
            img src=(largest.url) srcset=(sources.join(", ")) sizes=(sizes)
                width=(largest.width) height=(largest.height) alt=(alt)
                loading=[is_lazy.then_some("lazy")];
        }
    }
}

fn layout(context: &Context, title: &str, header: &Html, content: &Html, script: &Html) -> String {
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                @for font in context.fonts {
                    // The fonts themselves are loaded without cookies, which needs "crossorigin".
                    link rel="preconnect" href={ "https://" (font.file_host) } crossorigin;
                    link rel="stylesheet" href=(font.url);
                }
                link rel="stylesheet" href=(context.style);
                // Before the page is shown, so the menu doesn't appear for a moment.
                script src=(context.embed_script) {}
                (script)
            }
            body {
                header.has-logo[context.logo.is_some()] {
                    (header)
                    (menu(context))
                }
                // Right here, so the menu is ready before the page is shown.
                script src=(context.menu_script) {}
                main { (content) }
                (footer(context))
                // Only visible when the page is embedded.
                a.open-shop href="/" target="_blank" rel="noopener" { "Open shop" }
            }
        }
    };
    page.into_string()
}

fn footer(context: &Context) -> Html {
    html! {
        footer {
            @if let Some(homepage) = &context.shop.homepage {
                a href=(homepage) { (short_address(homepage)) }
            }
            span { "Made with " a href="https://microshopic.com" { "microshopic.com" } }
        }
    }
}

/// `https://www.example.com/` as people write it: `example.com`.
fn short_address(address: &str) -> &str {
    let short = address.split_once("://").map_or(address, |(_, rest)| rest);
    let short = short.split(['?', '#']).next().unwrap_or(short);
    let short = short.strip_prefix("www.").unwrap_or(short);
    short.trim_end_matches('/')
}

/// Links to all pages. The script moves the ones that don't fit under "More…". Without the script,
/// the links wrap onto more lines.
fn menu(context: &Context) -> Html {
    html! {
        nav {
            ul.menu {
                @for page in context.pages {
                    li { a href={ "/" (page.slug) } { (page.title) } }
                }
                li.more hidden {
                    details {
                        summary { "More…" }
                        ul {}
                    }
                }
            }
            a href="/cart" { "Cart" }
        }
    }
}
