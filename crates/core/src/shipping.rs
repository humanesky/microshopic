use std::collections::BTreeMap;

use toml::Value;

use crate::{
    Country, Currency, Problem, price,
    settings::{Fields, Reader, as_text, quote},
};

/// The line that stands for every country without a line of its own.
pub const OTHER: &str = "OTHER";

/// What shipping an order costs, by country. Amounts are in the currency's smallest unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shipping {
    /// Prices by country code, and by [`OTHER`] for all other countries.
    pub prices: BTreeMap<&'static str, u64>,
}

impl Shipping {
    /// The price for a country, or `None` if the shop doesn't ship there.
    pub fn price(&self, country: Country) -> Option<u64> {
        let price = self.prices.get(country.code());
        price.or_else(|| self.prices.get(OTHER)).copied()
    }
}

/// Reads the lines below `[shipping]`, given with their line numbers.
pub(crate) fn parse(
    lines: &[(usize, &str)],
    header: usize,
    currency: Currency,
) -> Result<Shipping, Vec<Problem>> {
    let mut reader = Reader::new(ShippingFields {
        currency,
        prices: BTreeMap::new(),
    });
    for (line, text) in lines {
        reader.read_line(*line, text);
    }
    if reader.problems.is_empty() && reader.fields.prices.is_empty() {
        reader.problems.push(Problem::new(
            header,
            "There are no shipping prices below this line",
            format!("Add a line like this: {}", reader.fields.example(OTHER)),
        ));
    }
    if reader.problems.is_empty() {
        Ok(Shipping {
            prices: reader.fields.prices,
        })
    } else {
        Err(reader.problems)
    }
}

struct ShippingFields {
    currency: Currency,
    prices: BTreeMap<&'static str, u64>,
}

impl Fields for ShippingFields {
    const KIND: &'static str = "country code";
    const NOT_A_SETTING: &'static str =
        "Write a country code and a price, for example US = \"5.00\"";

    fn find(key: &str) -> Option<&'static str> {
        if key == OTHER {
            return Some(OTHER);
        }
        Country::from_code(key).map(Country::code)
    }

    fn guess(key: &str) -> Option<&'static str> {
        match key.to_lowercase().as_str() {
            "other" | "others" | "rest" | "world" | "worldwide" | "default" | "*" => Some(OTHER),
            _ => Country::guess(key).map(Country::code),
        }
    }

    fn label(key: &str) -> String {
        format!("price for {key}")
    }

    fn set(&mut self, key: &'static str, value: &Value) -> Result<(), String> {
        let text = as_text(&Self::label(key), value)?;
        let amount = price::parse_or_free(text, self.currency.decimals())?
            .checked_mul(self.currency.stripe_factor())
            .ok_or("The price is too large")?;
        self.prices.insert(key, amount);
        Ok(())
    }

    fn forget(&mut self, key: &str) {
        self.prices.remove(key);
    }

    fn suggest(&self, _key: &str, text: &str) -> Option<String> {
        let decimals = self.currency.decimals();
        if text.eq_ignore_ascii_case("free") {
            return Some(quote(if decimals == 0 { "0" } else { "0.00" }));
        }
        if price::parse_or_free(text, decimals).is_ok() {
            return Some(quote(text));
        }
        price::suggest(text, decimals).map(|price| quote(&price))
    }

    fn example(&self, key: &str) -> String {
        let price = if self.currency.decimals() == 0 {
            "500"
        } else {
            "5.00"
        };
        format!("{key} = \"{price}\"")
    }

    fn unknown(key: &str) -> String {
        if key == "eu" || key == "europe" {
            "Add a line for each country, such as DE or FR, or use OTHER for all other countries"
        } else {
            "Use a two-letter code such as US, or OTHER for all other countries"
        }
        .to_owned()
    }
}
