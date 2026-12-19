//! Turns a submitted cart into a request to Stripe.

use std::collections::BTreeMap;

use form_urlencoded::Serializer;
use microshopic_core::{Country, MAX_QUANTITY, OTHER};
use serde::Deserialize;

/// What is for sale, written by `microshopic build`. All amounts are in the currency's smallest
/// unit.
#[derive(Debug, Deserialize)]
pub struct Catalog {
    currency: String,
    products: BTreeMap<String, Product>,
    /// Prices by country code, or "OTHER" for countries that aren't listed.
    shipping: BTreeMap<String, u64>,
    tax: Tax,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Tax {
    Included,
    Added,
}

#[derive(Debug, Deserialize)]
struct Product {
    name: String,
    price: u64,
    /// Address of the main image on this website.
    image: Option<String>,
}

/// A cart whose products and country are in the catalog.
#[derive(Debug)]
pub struct Order<'a> {
    catalog: &'a Catalog,
    items: BTreeMap<&'a str, (&'a Product, u32)>,
    country: Country,
    shipping: u64,
}

impl<'a> Order<'a> {
    /// Reads the cart's form. Prices come only from the catalog.
    ///
    /// Returns `None` if the cart is empty or doesn't fit the catalog, for example because a
    /// product has been sold since the page was opened.
    pub fn from_form(form: &str, catalog: &'a Catalog) -> Option<Self> {
        let mut items = BTreeMap::new();
        let mut country = None;
        for (key, value) in form_urlencoded::parse(form.as_bytes()) {
            if key == "country" {
                country = Country::from_code(&value);
            } else if let Some(sku) = key.strip_prefix("item-") {
                let quantity = if value.is_empty() {
                    0
                } else {
                    value.parse().ok().filter(|n| *n <= MAX_QUANTITY)?
                };
                if quantity == 0 {
                    continue;
                }
                let (sku, product) = catalog.products.get_key_value(sku)?;
                items.insert(sku.as_str(), (product, quantity));
            }
        }
        let country = country?;
        let prices = &catalog.shipping;
        let shipping = *prices.get(country.code()).or_else(|| prices.get(OTHER))?;
        (!items.is_empty()).then_some(Self {
            catalog,
            items,
            country,
            shipping,
        })
    }

    /// Whether the customer pays the same if Stripe doesn't calculate tax.
    pub fn includes_tax(&self) -> bool {
        self.catalog.tax == Tax::Included
    }

    /// The body of a request to create a Checkout Session.
    ///
    /// `origin` is the start of this website's address, such as `https://example.com`.
    pub fn to_stripe(&self, origin: &str, calculate_tax: bool) -> String {
        let currency = self.catalog.currency.to_lowercase();
        let tax_behavior = match self.catalog.tax {
            Tax::Included => "inclusive",
            Tax::Added => "exclusive",
        };
        let mut body = Serializer::new(String::new());
        body.append_pair("mode", "payment")
            .append_pair("success_url", &format!("{origin}/thank-you"))
            .append_pair("cancel_url", &format!("{origin}/cart"));
        if calculate_tax {
            body.append_pair("automatic_tax[enabled]", "true");
        }

        for (index, (sku, (product, quantity))) in self.items.iter().enumerate() {
            let item = format!("line_items[{index}]");
            let price = format!("{item}[price_data]");
            let details = format!("{price}[product_data]");
            body.append_pair(&format!("{item}[quantity]"), &quantity.to_string())
                .append_pair(&format!("{price}[currency]"), &currency)
                .append_pair(&format!("{price}[unit_amount]"), &product.price.to_string())
                .append_pair(&format!("{price}[tax_behavior]"), tax_behavior)
                .append_pair(&format!("{details}[name]"), &product.name)
                .append_pair(&format!("{details}[metadata][sku]"), sku);
            if let Some(image) = &product.image {
                body.append_pair(
                    &format!("{details}[images][0]"),
                    &format!("{origin}{image}"),
                );
            }
        }

        // Stripe can't choose a price by country, so it may only accept the chosen country.
        let rate = "shipping_options[0][shipping_rate_data]";
        body.append_pair(
            "shipping_address_collection[allowed_countries][0]",
            self.country.code(),
        )
        .append_pair(&format!("{rate}[type]"), "fixed_amount")
        .append_pair(
            &format!("{rate}[display_name]"),
            &format!("Shipping to {}", self.country.name()),
        )
        .append_pair(
            &format!("{rate}[fixed_amount][amount]"),
            &self.shipping.to_string(),
        )
        .append_pair(&format!("{rate}[fixed_amount][currency]"), &currency)
        .append_pair(&format!("{rate}[tax_behavior]"), tax_behavior);
        body.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Catalog {
        serde_json::from_str(
            r#"{
                "currency": "USD",
                "products": {
                    "cup": { "name": "Cup & saucer", "price": 1250, "image": "/_shop/a.jpg" },
                    "mug": { "name": "Mug", "price": 2400, "image": null }
                },
                "shipping": { "US": 500, "NO": 0, "OTHER": 1500 },
                "tax": "included"
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn takes_prices_from_the_catalog() {
        let catalog = catalog();
        let form = "item-cup=2&item-mug=0&country=US&price=1&item-cup%5Bprice%5D=";
        let body = Order::from_form(form, &catalog)
            .unwrap()
            .to_stripe("https://shop.test", true);
        let pairs: Vec<(String, String)> = form_urlencoded::parse(body.as_bytes())
            .into_owned()
            .collect();
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (&**k, &**v)).collect();
        assert_eq!(
            pairs,
            [
                ("mode", "payment"),
                ("success_url", "https://shop.test/thank-you"),
                ("cancel_url", "https://shop.test/cart"),
                ("automatic_tax[enabled]", "true"),
                ("line_items[0][quantity]", "2"),
                ("line_items[0][price_data][currency]", "usd"),
                ("line_items[0][price_data][unit_amount]", "1250"),
                ("line_items[0][price_data][tax_behavior]", "inclusive"),
                (
                    "line_items[0][price_data][product_data][name]",
                    "Cup & saucer"
                ),
                (
                    "line_items[0][price_data][product_data][metadata][sku]",
                    "cup"
                ),
                (
                    "line_items[0][price_data][product_data][images][0]",
                    "https://shop.test/_shop/a.jpg"
                ),
                ("shipping_address_collection[allowed_countries][0]", "US"),
                (
                    "shipping_options[0][shipping_rate_data][type]",
                    "fixed_amount"
                ),
                (
                    "shipping_options[0][shipping_rate_data][display_name]",
                    "Shipping to United States"
                ),
                (
                    "shipping_options[0][shipping_rate_data][fixed_amount][amount]",
                    "500"
                ),
                (
                    "shipping_options[0][shipping_rate_data][fixed_amount][currency]",
                    "usd"
                ),
                (
                    "shipping_options[0][shipping_rate_data][tax_behavior]",
                    "inclusive"
                ),
            ]
        );
    }

    #[test]
    fn tells_stripe_how_to_treat_tax() {
        let mut catalog = catalog();
        for (tax, behavior) in [(Tax::Included, "inclusive"), (Tax::Added, "exclusive")] {
            catalog.tax = tax;
            let order = Order::from_form("item-cup=1&item-mug=1&country=US", &catalog).unwrap();
            assert_eq!(order.includes_tax(), tax == Tax::Included);
            for calculate in [true, false] {
                let body = order.to_stripe("https://shop.test", calculate);
                let pairs: Vec<_> = form_urlencoded::parse(body.as_bytes()).collect();
                let behaviors: Vec<&str> = pairs
                    .iter()
                    .filter(|(key, _)| key.ends_with("[tax_behavior]"))
                    .map(|(_, value)| &**value)
                    .collect();
                assert_eq!(behaviors, [behavior; 3]);
                let is_asked = pairs
                    .iter()
                    .any(|(key, value)| key == "automatic_tax[enabled]" && value == "true");
                assert_eq!(is_asked, calculate);
            }
        }
    }

    #[test]
    fn finds_the_shipping_price() {
        let mut catalog = catalog();
        let price = |catalog: &Catalog, country: &str| {
            let form = format!("item-mug=1&country={country}");
            Order::from_form(&form, catalog).map(|order| order.shipping)
        };
        assert_eq!(price(&catalog, "US"), Some(500));
        assert_eq!(price(&catalog, "NO"), Some(0));
        assert_eq!(price(&catalog, "JP"), Some(1500));
        for wrong in ["OTHER", "XX", "us", ""] {
            assert_eq!(price(&catalog, wrong), None, "{wrong}");
        }
        catalog.shipping.remove(OTHER);
        assert_eq!(price(&catalog, "JP"), None);
    }

    #[test]
    fn rejects_carts_that_do_not_fit_the_catalog() {
        let catalog = catalog();
        for form in [
            "",
            "country=US",
            "item-mug=0&country=US",
            "item-mug=00&country=US",
            "item-mug=&country=US",
            "item-mug=1",
            "item-mug=1&item-sold=1&country=US",
            "item-mug=-1&country=US",
            "item-mug=1.5&country=US",
            "item-mug=11&country=US",
            "item-mug=99999999999&country=US",
        ] {
            assert!(Order::from_form(form, &catalog).is_none(), "{form}");
        }
    }
}
