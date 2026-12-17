//! Content parsing and validation for Microshopic.

mod price;
mod problem;
mod product;
mod suggest;

pub use problem::Problem;
pub use product::{Product, Status, parse_product};
