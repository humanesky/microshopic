//! Content parsing and validation for Microshopic.

mod country;
mod currency;
mod description;
mod font;
mod page;
mod price;
mod problem;
mod product;
mod settings;
mod shipping;
mod shop;
mod suggest;
mod theme;

/// The most of one product that a customer can order at once.
pub const MAX_QUANTITY: u32 = 10;

pub use country::Country;
pub use currency::Currency;
pub use description::render as render_description;
pub use font::FontImport;
pub use page::{check_page, render_page};
pub use problem::Problem;
pub use product::{Product, Status, parse_product};
pub use shipping::{OTHER, Shipping};
pub use shop::{InvalidShop, Shop, Tax, ThemeSetting, parse_shop, theme_name};
pub use theme::{BUILT_IN_THEMES, Theme, parse_theme};
