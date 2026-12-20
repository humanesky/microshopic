use toml::Value;

use crate::{
    Country, Currency, Problem, Shipping,
    settings::{Fields, Reader, as_text, quote, split_setting},
    shipping,
    suggest::closest,
};

/// The setting for showing the name next to the logo.
const SHOW_NAME: &str = "show-shop-name";
const TRUE_OR_FALSE: &str = "true or false";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shop {
    pub name: String,
    pub currency: Currency,
    pub tax: Tax,
    pub shipping: Shipping,
    pub theme: Option<ThemeSetting>,
    /// The line in `shop.toml` that hides the name, so that only the logo is shown.
    pub name_hidden_at: Option<usize>,
    /// The address of the owner's own website.
    pub homepage: Option<String>,
}

/// The theme that a shop asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeSetting {
    /// The start of its file name.
    pub name: String,
    /// The line in `shop.toml`.
    pub line: usize,
}

/// How the prices in a shop relate to tax.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tax {
    /// Customers pay exactly the prices on the pages.
    #[default]
    Included,
    /// Stripe adds tax to the prices at checkout.
    Added,
}

impl Tax {
    /// How it's written in `shop.toml`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Included => "included",
            Self::Added => "added",
        }
    }
}

/// A `shop.toml` with problems.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidShop {
    /// The currency, if that part is fine, so prices can still be checked.
    pub currency: Option<Currency>,
    /// The theme, if that part is fine, so it can still be checked.
    pub theme: Option<ThemeSetting>,
    /// The line that hides the name, if that part is fine.
    pub name_hidden_at: Option<usize>,
    pub problems: Vec<Problem>,
}

/// Parses `shop.toml`. On failure, returns every problem found.
pub fn parse_shop(source: &str) -> Result<Shop, InvalidShop> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut reader = Reader::new(ShopFields {
        name: None,
        currency: None,
        tax: Tax::default(),
        theme: None,
        show_name: true,
        homepage: None,
    });
    // The line that says [shipping], and the lines below it.
    let mut header = None;
    let mut shipping_lines = Vec::new();
    for (index, text) in source.lines().enumerate() {
        let line = index + 1;
        if let Some((section, is_right)) = section_name(text) {
            read_header(line, section, &mut header, &mut reader.problems);
            if section == "shipping" && header == Some(line) && !is_right {
                reader.problems.push(Problem::new(
                    line,
                    "This line isn't written correctly",
                    "Replace it with [shipping]",
                ));
            }
        } else if header.is_none() {
            reader.read_line(line, text);
        } else if is_shop_setting(text) {
            reader.problems.push(Problem::new(
                line,
                "This setting is in the wrong place",
                "Move it above the line that says [shipping]",
            ));
            reader.read_line(line, text);
        } else {
            shipping_lines.push((line, text));
        }
    }
    reader.require("name", 1);
    reader.require("currency", 1);

    let theme_line = reader.line_of("theme");
    let show_name_line = reader.line_of(SHOW_NAME);
    let mut problems = reader.problems;
    let ShopFields {
        name,
        currency,
        tax,
        theme,
        show_name,
        homepage,
    } = reader.fields;
    let name_hidden_at = show_name_line.filter(|_| !show_name);
    let theme = theme
        .zip(theme_line)
        .map(|(name, line)| ThemeSetting { name, line });
    let shipping = if let Some(header) = header {
        // USD accepts whole prices and prices with decimals, so an unknown currency doesn't cause
        // misleading problems.
        let currency = currency.unwrap_or(Currency::USD);
        shipping::parse(&shipping_lines, header, currency)
            .map_err(|found| problems.extend(found))
            .ok()
    } else {
        problems.push(Problem::new(
            1,
            "The shipping prices are missing",
            "Add a line that says [shipping]. Below it, add a line for each country, for example \
             US = \"5.00\"",
        ));
        None
    };

    match (name, currency, shipping) {
        (Some(name), Some(currency), Some(shipping)) if problems.is_empty() => Ok(Shop {
            name,
            currency,
            tax,
            shipping,
            theme,
            name_hidden_at,
            homepage,
        }),
        _ => {
            problems.sort_by_key(|problem| problem.line);
            Err(InvalidShop {
                currency,
                theme,
                name_hidden_at,
                problems,
            })
        }
    }
}

/// Returns `x` for a line that says `[x]`, and whether its brackets are right.
fn section_name(line: &str) -> Option<(&str, bool)> {
    let line = line.split('#').next()?.trim();
    let inside = line.strip_prefix('[')?;
    let name = inside.trim_start_matches(['[', ' ']);
    let name = name.split(']').next()?.trim();
    let is_right = inside.strip_suffix(']').map(str::trim) == Some(name);
    Some((name, is_right))
}

fn read_header(
    line: usize,
    section: &str,
    header: &mut Option<usize>,
    problems: &mut Vec<Problem>,
) {
    let is_shipping = section == "shipping";
    if is_shipping && let Some(first) = header {
        problems.push(Problem::new(
            line,
            format!("There is already a [shipping] line on line {first}"),
            "Remove this line and keep all shipping prices together",
        ));
    } else if is_shipping {
        *header = Some(line);
    } else if closest(section, &["shipping"]).is_some() {
        problems.push(Problem::new(
            line,
            format!("There is no section called [{section}]"),
            "Did you mean [shipping]?",
        ));
        header.get_or_insert(line);
    } else {
        problems.push(Problem::new(
            line,
            format!("There is no section called [{section}]"),
            "Remove this line. The only section is [shipping]",
        ));
    }
}

fn is_shop_setting(line: &str) -> bool {
    let is_known = |key: &str| ShopFields::find(key).is_some();
    split_setting(line.trim(), is_known).is_some_and(|setting| is_known(setting.key))
}

struct ShopFields {
    name: Option<String>,
    currency: Option<Currency>,
    tax: Tax,
    theme: Option<String>,
    show_name: bool,
    homepage: Option<String>,
}

impl Fields for ShopFields {
    const KEYS: &'static [&'static str] =
        &["name", "currency", "tax", "theme", SHOW_NAME, "homepage"];
    const NOT_A_SETTING: &'static str = "Remove it, or start it with # to keep it as a note";

    fn set(&mut self, key: &str, value: &Value) -> Result<(), String> {
        if key == SHOW_NAME {
            let label = Self::label(key);
            self.show_name = value
                .as_bool()
                .ok_or_else(|| format!("The {label} must be {TRUE_OR_FALSE} without quotes"))?;
            return Ok(());
        }
        let text = as_text(key, value)?;
        match key {
            "name" => self.name = Some(text.to_owned()),
            "tax" => {
                self.tax = [Tax::Included, Tax::Added]
                    .into_iter()
                    .find(|tax| tax.name() == text)
                    .ok_or("The tax must be \"included\" or \"added\"")?;
            }
            "theme" => {
                if theme_name(text).as_deref() != Some(text) {
                    return Err("The theme must be a name with only a-z, 0-9 and hyphens".into());
                }
                self.theme = Some(text.to_owned());
            }
            "homepage" => {
                if !is_web_address(text) {
                    return Err(
                        "The homepage must be a full address, starting with https://".into(),
                    );
                }
                self.homepage = Some(text.to_owned());
            }
            _ => {
                let currency = Currency::from_code(text)
                    .ok_or_else(|| format!("\"{text}\" is not a currency that Stripe supports"))?;
                self.currency = Some(currency);
            }
        }
        Ok(())
    }

    fn guess(key: &str) -> Option<&'static str> {
        closest(&key.replace('_', "-"), Self::KEYS)
    }

    fn label(key: &str) -> String {
        if key == SHOW_NAME {
            format!("{key} setting")
        } else {
            key.to_owned()
        }
    }

    fn unquoted(key: &str) -> Option<&'static str> {
        (key == SHOW_NAME).then_some(TRUE_OR_FALSE)
    }

    fn forget(&mut self, key: &str) {
        match key {
            "name" => self.name = None,
            "tax" => self.tax = Tax::default(),
            "theme" => self.theme = None,
            SHOW_NAME => self.show_name = true,
            "homepage" => self.homepage = None,
            _ => self.currency = None,
        }
    }

    fn suggest(&self, key: &str, text: &str) -> Option<String> {
        if key == "name" {
            return Some(quote(text));
        }
        if key == "tax" {
            let tax = match text.to_lowercase().as_str() {
                "included" | "include" | "includes" | "inclusive" => Tax::Included,
                "added" | "add" | "exclusive" | "excluded" => Tax::Added,
                _ => return None,
            };
            return Some(quote(tax.name()));
        }
        if key == "theme" {
            return theme_name(text).map(|name| quote(&name));
        }
        if key == "homepage" {
            let address = format!("https://{text}");
            return is_web_address(&address).then(|| quote(&address));
        }
        if key == SHOW_NAME {
            return match text.to_lowercase().as_str() {
                "true" | "yes" | "on" | "1" => Some("true".to_owned()),
                "false" | "no" | "off" | "0" => Some("false".to_owned()),
                _ => None,
            };
        }
        // "$" and "¥" are missing, because several currencies use them.
        let code = match text.to_lowercase().as_str() {
            "€" | "euro" | "euros" => "EUR",
            "£" => "GBP",
            _ => Currency::from_code(text)?.code(),
        };
        Some(quote(code))
    }

    fn example(&self, key: &str) -> String {
        match key {
            "name" => "name = \"My shop\"",
            "tax" => "tax = \"included\"",
            "theme" => "theme = \"paper\"",
            SHOW_NAME => "show-shop-name = false",
            "homepage" => "homepage = \"https://example.com\"",
            _ => "currency = \"USD\"",
        }
        .to_owned()
    }

    fn options(&self, key: &str) -> Option<String> {
        let options = match key {
            "currency" => "Use a three-letter code in quotes, such as \"USD\", \"EUR\" or \"JPY\"",
            SHOW_NAME => {
                "Use true to show the name next to the logo, or false to show only the logo"
            }
            "tax" => {
                "Use \"included\" if your prices already have tax in them, or \"added\" if Stripe \
                 should add it at checkout"
            }
            _ => return None,
        };
        Some(options.to_owned())
    }

    fn hint(key: &str) -> Option<&'static str> {
        Some(match key {
            "title" => "Use \"name\" for the shop's name",
            "logo" | "image" | "picture" => {
                "Remove this line. Upload the logo as logo.png, next to shop.toml, and it's shown \
                 by itself"
            }
            "show-name" | "show_name" | "hide-name" | "hide_name" | "hide-shop-name"
            | "hide_shop_name" => "To show only the logo, write show-shop-name = false",
            "website" | "site" | "url" | "link" | "home" => {
                "Use \"homepage\" for your own website, for example homepage = \"https://example.com\""
            }
            "vat" | "gst" | "sales_tax" => {
                "Use \"tax\" to say if your prices have tax in them, for example tax = \"included\""
            }
            "style" | "colors" | "font" | "fonts" => {
                "Use \"theme\" to choose a theme, for example theme = \"paper\""
            }
            "shipping" | "ship_to" => {
                "Write [shipping] on its own line. Below it, add a line for each country, for \
                 example US = \"5.00\""
            }
            "other" => "Move it below a line that says [shipping]",
            _ if key.len() == 2 && Country::guess(key).is_some() => {
                "Move it below a line that says [shipping]"
            }
            _ => return None,
        })
    }
}

/// Whether `text` is a full address of a public website.
fn is_web_address(text: &str) -> bool {
    let Some((scheme, rest)) = text.split_once("://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let (host, port) = host.split_once(':').unwrap_or((host, "443"));
    let is_label =
        |label: &str| !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '-');
    matches!(scheme, "https" | "http")
        && port.chars().all(|c| c.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|port| port > 0)
        && host.contains('.')
        && host.split('.').all(is_label)
        && !text.contains(|c: char| c.is_whitespace() || c.is_control())
}

/// The name of a theme that `text` stands for, which can also be the path of its file.
pub fn theme_name(text: &str) -> Option<String> {
    let text = text.to_lowercase();
    let text = text.rsplit('/').next().unwrap_or(&text);
    let text = text.strip_suffix(".json").unwrap_or(text);
    let text = text.strip_suffix(".tokens").unwrap_or(text);
    let text = text.trim();
    // The template has a theme called _custom.
    let (start, name) = text
        .strip_prefix('_')
        .map_or(("", text), |rest| ("_", rest));
    let name = name.replace([' ', '_'], "-");
    let is_fine = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    (!name.is_empty() && name.chars().all(is_fine)).then(|| format!("{start}{name}"))
}
