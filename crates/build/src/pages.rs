use maud::{DOCTYPE, Html, html};
use microshopic_core::{Shop, Status, render_description};

use crate::build::{Image, ListedProduct};

/// How wide pictures are shown, so browsers can choose the right size. Matches `style.css`.
const IN_GRID: &str = "(min-width: 72rem) 22rem, (min-width: 48rem) 33vw, 50vw";
const ON_PAGE: &str = "(min-width: 72rem) 42rem, (min-width: 48rem) 60vw, 100vw";

/// What every page needs.
pub struct Context<'a> {
    pub shop: &'a Shop,
    /// Address of the stylesheet.
    pub style: &'a str,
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
    layout(context, name, &html! { h1.shop-name { (name) } }, &content)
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
        let image = listed.images.iter().find(|image| image.path == path);
        image.map_or_else(String::new, |image| {
            picture(image, alt, ON_PAGE, true).into_string()
        })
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
                div.description { (Html::from_already_escaped(description)) }
            }
        }
    };
    let title = format!("{} - {}", product.name, context.shop.name);
    layout(context, &title, &home_link(context), &content)
}

pub fn not_found(context: &Context) -> String {
    let content = html! {
        h1 { "Page not found" }
        p { a href="/" { "See all products" } }
    };
    let title = format!("Page not found - {}", context.shop.name);
    layout(context, &title, &home_link(context), &content)
}

fn home_link(context: &Context) -> Html {
    html! { p.shop-name { a href="/" { (context.shop.name) } } }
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

fn layout(context: &Context, title: &str, header: &Html, content: &Html) -> String {
    let page = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="stylesheet" href=(context.style);
            }
            body {
                header { (header) }
                main { (content) }
            }
        }
    };
    page.into_string()
}
