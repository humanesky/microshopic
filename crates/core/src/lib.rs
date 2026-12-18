//! Content parsing and validation for Microshopic.

mod country;
mod currency;
mod description;
mod price;
mod problem;
mod product;
mod settings;
mod shipping;
mod shop;
mod suggest;

/// The most of one product that a customer can order at once.
pub const MAX_QUANTITY: u32 = 10;

pub use country::Country;
pub use currency::Currency;
pub use description::render as render_description;
pub use problem::Problem;
pub use product::{Product, Status, parse_product};
pub use shipping::{OTHER, Shipping};
pub use shop::{InvalidShop, Shop, parse_shop};
