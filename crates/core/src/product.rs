use std::ops::Range;

use toml::Value;

use crate::{
    Currency, Problem, description, price,
    settings::{Fields, Reader, as_text, quote, split_setting},
    suggest::closest,
};

const FENCE: &str = "+++";
const KEYS: [&str; 4] = ["name", "price", "status", "order"];
const STATUSES: [&str; 3] = ["available", "sold", "hidden"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub name: String,
    /// Price in the currency's smallest unit, as Stripe expects it.
    pub price: u64,
    pub status: Status,
    pub order: Option<i64>,
    /// Markdown source of the description.
    pub description: String,
    /// 1-based line where `description` starts, for reporting problems in it.
    pub description_line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Available,
    Sold,
    Hidden,
}

/// Parses a `product.md` file: settings between two `+++` lines, then the description.
///
/// The settings are TOML, limited to one setting per line. On failure, returns every problem found.
///
/// `images` are the paths of the product's images, relative to its folder.
pub fn parse_product(
    source: &str,
    currency: Currency,
    images: &[String],
) -> Result<Product, Vec<Problem>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let lines: Vec<&str> = source.lines().collect();
    let mut problems = Vec::new();

    let Some(layout) = find_layout(&lines, &mut problems) else {
        return Err(problems);
    };

    let mut reader = Reader::new(ProductFields {
        currency,
        name: None,
        price: None,
        status: Status::default(),
        order: None,
    });
    for (index, line) in lines.iter().enumerate() {
        if layout.settings.contains(&index) {
            reader.read_line(index + 1, line);
        }
    }
    reader.require("name", layout.settings.start.max(1));
    reader.require("price", layout.settings.start.max(1));
    problems.append(&mut reader.problems);

    let skipped = lines
        .iter()
        .skip(layout.description)
        .take_while(|line| line.trim().is_empty())
        .count();
    let start = layout.description + skipped;
    let description: Vec<&str> = lines.iter().skip(start).copied().collect();
    let description = description.join("\n").trim_end().to_owned();
    problems.extend(description::check(
        &description,
        start + 1,
        images,
        &description::DESCRIPTION,
    ));

    match reader.fields {
        ProductFields {
            name: Some(name),
            price: Some(price),
            status,
            order,
            ..
        } if problems.is_empty() => Ok(Product {
            name,
            price,
            status,
            order,
            description,
            description_line: start + 1,
        }),
        _ => {
            problems.sort_by_key(|problem| problem.line);
            Err(problems)
        }
    }
}

struct ProductFields {
    currency: Currency,
    name: Option<String>,
    price: Option<u64>,
    status: Status,
    order: Option<i64>,
}

impl ProductFields {
    fn stripe_amount(&self, price: &str) -> Result<u64, String> {
        price::parse(price, self.currency.decimals())?
            .checked_mul(self.currency.stripe_factor())
            .ok_or_else(|| "The price is too large".into())
    }
}

impl Fields for ProductFields {
    const KEYS: &'static [&'static str] = &KEYS;
    const NOT_A_SETTING: &'static str =
        "Remove it, or move it below the second +++ line if it belongs to the description";

    fn set(&mut self, key: &str, value: &Value) -> Result<(), String> {
        match key {
            "name" => self.name = Some(as_text(key, value)?.to_owned()),
            "price" => {
                self.price = Some(self.stripe_amount(as_text(key, value)?)?);
            }
            "status" => {
                self.status = match as_text(key, value)? {
                    "available" => Status::Available,
                    "sold" => Status::Sold,
                    "hidden" => Status::Hidden,
                    other => return Err(format!("\"{other}\" is not a status")),
                }
            }
            _ => match value {
                Value::Integer(order) => self.order = Some(*order),
                _ => return Err("The order must be a whole number without quotes".into()),
            },
        }
        Ok(())
    }

    fn forget(&mut self, key: &str) {
        match key {
            "name" => self.name = None,
            "price" => self.price = None,
            "status" => self.status = Status::default(),
            _ => self.order = None,
        }
    }

    fn suggest(&self, key: &str, text: &str) -> Option<String> {
        match key {
            "name" => Some(quote(text)),
            "price" => price::suggest(text, self.currency.decimals())
                .filter(|price| self.stripe_amount(price).is_ok())
                .map(|price| quote(&price)),
            "status" => closest(text, &STATUSES).map(quote),
            _ => text.parse::<i64>().ok().map(|order| order.to_string()),
        }
    }

    fn example(&self, key: &str) -> String {
        match key {
            "name" => "name = \"Blue mug\"",
            "price" if self.currency.decimals() == 0 => "price = \"2400\"",
            "price" => "price = \"24.00\"",
            "status" => "status = \"available\"",
            _ => "order = 10",
        }
        .to_owned()
    }

    fn options(&self, key: &str) -> Option<String> {
        (key == "status").then(|| format!("Use one of: {}", STATUSES.join(", ")))
    }

    fn unquoted(key: &str) -> Option<&'static str> {
        (key == "order").then_some("a whole number")
    }

    fn hint(key: &str) -> Option<&'static str> {
        Some(match key {
            "title" => "Use \"name\" for the product's name",
            "sku" | "id" | "slug" => "Remove this line: the folder name is the SKU",
            "image" | "images" | "picture" | "pictures" | "photo" | "photos" | "gallery" => {
                "Remove this line: the gallery shows every image in the product's folder"
            }
            "description" | "text" => "Write the description below the second +++ line",
            "currency" => "Remove this line: the currency is set in shop.toml",
            _ => return None,
        })
    }
}

/// Where the parts of the file are, as 0-based line indexes.
struct Layout {
    settings: Range<usize>,
    description: usize,
}

/// Finds the settings. If a `+++` line is missing or mistyped, reports it and works out where it
/// belongs, so the settings still get checked.
fn find_layout(lines: &[&str], problems: &mut Vec<Problem>) -> Option<Layout> {
    let Some((first, opening)) = lines
        .iter()
        .map(|line| line.trim())
        .enumerate()
        .find(|(_, line)| !line.is_empty())
    else {
        problems.push(Problem::new(
            1,
            "The file is empty",
            "Add the product's settings between two +++ lines",
        ));
        return None;
    };

    let start = if opening == FENCE {
        first + 1
    } else if is_mistyped_fence(opening) {
        problems.push(Problem::new(
            first + 1,
            "The settings must start with a +++ line",
            "Replace this line with +++",
        ));
        first + 1
    } else {
        problems.push(Problem::new(
            first + 1,
            "The +++ line before the settings is missing",
            "Add a line with only +++ above this one",
        ));
        if !looks_like_setting(opening) {
            return None;
        }
        first
    };

    let rest = || lines.iter().map(|line| line.trim()).enumerate().skip(start);
    if let Some((end, _)) = rest().find(|(_, line)| *line == FENCE) {
        return Some(Layout {
            settings: start..end,
            description: end + 1,
        });
    }

    let is_filler = |line: &str| line.is_empty() || line.starts_with('#');
    match rest().find(|(_, line)| !is_filler(line) && !looks_like_setting(line)) {
        Some((end, line)) if is_mistyped_fence(line) => {
            problems.push(Problem::new(
                end + 1,
                "The settings must end with a +++ line",
                "Replace this line with +++",
            ));
            Some(Layout {
                settings: start..end,
                description: end + 1,
            })
        }
        found => {
            // The settings end after the last line that looks like one.
            let limit = found.map_or(lines.len(), |(index, _)| index);
            let end = rest()
                .take_while(|(index, _)| *index < limit)
                .filter(|(_, line)| !is_filler(line))
                .last()
                .map_or(start, |(index, _)| index + 1);
            problems.push(Problem::new(
                end.max(1),
                "The +++ line after the settings is missing",
                "Add a line with only +++ below this one",
            ));
            Some(Layout {
                settings: start..end,
                description: end,
            })
        }
    }
}

fn is_mistyped_fence(line: &str) -> bool {
    line.len() >= 2
        && ['+', '-', '=']
            .iter()
            .any(|c| line.chars().all(|l| l == *c))
}

fn looks_like_setting(line: &str) -> bool {
    !is_mistyped_fence(line)
        && split_setting(line, |key| KEYS.contains(&key)).is_some_and(|setting| {
            !setting.key.is_empty()
                && setting
                    .key
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        })
}
