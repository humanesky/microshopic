use toml::Value;

use crate::{
    Currency, Problem,
    settings::{Fields, Reader, as_text, quote},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shop {
    pub name: String,
    pub currency: Currency,
}

/// A `shop.toml` with problems.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidShop {
    /// The currency, if that part is fine, so prices can still be checked.
    pub currency: Option<Currency>,
    pub problems: Vec<Problem>,
}

/// Parses `shop.toml`. On failure, returns every problem found.
pub fn parse_shop(source: &str) -> Result<Shop, InvalidShop> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut reader = Reader::new(ShopFields {
        name: None,
        currency: None,
    });
    for (index, line) in source.lines().enumerate() {
        reader.read_line(index + 1, line);
    }
    reader.require("name", 1);
    reader.require("currency", 1);

    let mut problems = reader.problems;
    match reader.fields {
        ShopFields {
            name: Some(name),
            currency: Some(currency),
        } if problems.is_empty() => Ok(Shop { name, currency }),
        ShopFields { currency, .. } => {
            problems.sort_by_key(|problem| problem.line);
            Err(InvalidShop { currency, problems })
        }
    }
}

struct ShopFields {
    name: Option<String>,
    currency: Option<Currency>,
}

impl Fields for ShopFields {
    const KEYS: &'static [&'static str] = &["name", "currency"];
    const NOT_A_SETTING: &'static str = "Remove it, or start it with # to keep it as a note";

    fn set(&mut self, key: &str, value: &Value) -> Result<(), String> {
        let text = as_text(key, value)?;
        if key == "name" {
            self.name = Some(text.to_owned());
        } else {
            let currency = Currency::from_code(text)
                .ok_or_else(|| format!("\"{text}\" is not a currency that Stripe supports"))?;
            self.currency = Some(currency);
        }
        Ok(())
    }

    fn forget(&mut self, key: &str) {
        if key == "name" {
            self.name = None;
        } else {
            self.currency = None;
        }
    }

    fn suggest(&self, key: &str, text: &str) -> Option<String> {
        if key == "name" {
            return Some(quote(text));
        }
        // "$" and "¥" are missing, because several currencies use them.
        let code = match text.to_lowercase().as_str() {
            "€" | "euro" | "euros" => "EUR",
            "£" => "GBP",
            _ => Currency::from_code(text)?.code(),
        };
        Some(quote(code))
    }

    fn example(&self, key: &str) -> &'static str {
        if key == "name" {
            "name = \"My shop\""
        } else {
            "currency = \"USD\""
        }
    }

    fn options(&self, key: &str) -> Option<String> {
        (key == "currency").then(|| {
            "Use a three-letter code in quotes, such as \"USD\", \"EUR\" or \"JPY\"".to_owned()
        })
    }

    fn hint(key: &str) -> Option<&'static str> {
        Some(match key {
            "title" => "Use \"name\" for the shop's name",
            "theme" | "allowed_font_hosts" => "Remove this line: themes are not supported yet",
            _ => return None,
        })
    }
}
