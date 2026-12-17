use std::ops::Range;

use toml::{Table, Value};

use crate::{Problem, price, suggest::closest};

const FENCE: &str = "+++";
const KEYS: [&str; 4] = ["name", "price", "status", "order"];
const STATUSES: [&str; 3] = ["available", "sold", "hidden"];
const QUOTES: [char; 9] = ['"', '\'', '“', '”', '„', '‘', '’', '«', '»'];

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
/// The settings are TOML, limited to one setting per line. Reading each line on its own means
/// one broken line can't hide problems in the others. On failure, returns every problem found.
///
/// `decimals` is how many decimals the shop's currency has: 2 for USD, 0 for JPY.
pub fn parse_product(source: &str, decimals: usize) -> Result<Product, Vec<Problem>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let lines: Vec<&str> = source.lines().collect();
    let mut problems = Vec::new();

    let Some(layout) = find_layout(&lines, &mut problems) else {
        return Err(problems);
    };

    let mut settings = Settings::new(decimals, problems);
    for (index, line) in lines.iter().enumerate() {
        if layout.settings.contains(&index) {
            settings.read_line(index + 1, line.trim());
        }
    }
    settings.require("name", layout.settings.start.max(1));
    settings.require("price", layout.settings.start.max(1));

    let skipped = lines
        .iter()
        .skip(layout.description)
        .take_while(|line| line.trim().is_empty())
        .count();
    let start = layout.description + skipped;
    let description: Vec<&str> = lines.iter().skip(start).copied().collect();

    match settings {
        Settings {
            name: Some(name),
            price: Some(price),
            status,
            order,
            problems,
            ..
        } if problems.is_empty() => Ok(Product {
            name,
            price,
            status,
            order,
            description: description.join("\n").trim_end().to_owned(),
            description_line: start + 1,
        }),
        Settings { mut problems, .. } => {
            problems.sort_by_key(|problem| problem.line);
            Err(problems)
        }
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
        && split_setting(line).is_some_and(|setting| {
            !setting.key.is_empty()
                && setting
                    .key
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        })
}

struct Setting<'a> {
    key: &'a str,
    value: &'a str,
    has_equals: bool,
}

/// Splits `key = value`, and also `key: value` and `key value` if the key is a known one.
fn split_setting(line: &str) -> Option<Setting<'_>> {
    let known = |key: &str| KEYS.iter().any(|known| key.eq_ignore_ascii_case(known));
    if let Some((key, value)) = line.split_once(':')
        && known(key.trim())
    {
        return Some(Setting {
            key: key.trim(),
            value: value.trim(),
            has_equals: false,
        });
    }
    if let Some((key, value)) = line.split_once('=') {
        return Some(Setting {
            key: key.trim().trim_matches(QUOTES),
            value: value.trim(),
            has_equals: true,
        });
    }
    let (key, value) = line.split_once(char::is_whitespace)?;
    KEYS.contains(&key).then(|| Setting {
        key,
        value: value.trim(),
        has_equals: false,
    })
}

/// Removes the quotes around a value, whatever kind they are and even if one is missing.
fn unquote(value: &str) -> &str {
    let value = value.strip_prefix(QUOTES).unwrap_or(value);
    value.strip_suffix(QUOTES).unwrap_or(value).trim()
}

struct Settings {
    decimals: usize,
    problems: Vec<Problem>,
    /// Settings found so far and their lines, including ones with a broken value.
    seen: Vec<(&'static str, usize)>,
    name: Option<String>,
    price: Option<u64>,
    status: Status,
    order: Option<i64>,
}

impl Settings {
    fn new(decimals: usize, problems: Vec<Problem>) -> Self {
        Self {
            decimals,
            problems,
            seen: Vec::new(),
            name: None,
            price: None,
            status: Status::default(),
            order: None,
        }
    }

    fn report(&mut self, line: usize, message: impl Into<String>, help: impl Into<String>) {
        self.problems.push(Problem::new(line, message, help));
    }

    fn require(&mut self, key: &str, line: usize) {
        if !self.seen.iter().any(|(seen, _)| *seen == key) {
            let help = format!("Add a line like this: {}", self.example(key));
            self.report(line, format!("The {key} is missing"), help);
        }
    }

    fn read_line(&mut self, line: usize, text: &str) {
        if text.is_empty() || text.starts_with('#') {
            return;
        }
        if text.starts_with('[') {
            self.report(
                line,
                "Sections in [brackets] are not used here",
                "Remove this line",
            );
            return;
        }
        let Some(setting) = split_setting(text) else {
            self.report(
                line,
                "This line is not a setting",
                "Remove it, or move it below the second +++ line if it belongs to the description",
            );
            return;
        };
        let Some(key) = self.check_key(line, setting.key) else {
            return;
        };

        if let Some((_, first)) = self.seen.iter().find(|(seen, _)| *seen == key) {
            let message = format!("The {key} is already set on line {first}");
            self.report(line, message, "Remove one of the two lines");
            return;
        }
        self.seen.push((key, line));

        let parsed = toml::from_str::<Table>(text)
            .ok()
            .and_then(|table| table.into_iter().next());
        match parsed {
            Some((_, value)) => self.read_value(line, key, &value, setting.value),
            None => {
                let message = describe_syntax(key, &setting);
                let help = self.fix(key, setting.value);
                self.report(line, message, help);
            }
        }
    }

    /// Returns the setting that `key` stands for, reporting it if it's misspelled or unknown.
    fn check_key(&mut self, line: usize, key: &str) -> Option<&'static str> {
        if let Some(known) = KEYS.iter().find(|known| **known == key) {
            return Some(known);
        }
        let message = format!("There is no setting called \"{key}\"");
        if let Some(known) = closest(key, &KEYS) {
            self.report(line, message, format!("Did you mean \"{known}\"?"));
            return Some(known);
        }
        let help = match key.to_lowercase().as_str() {
            "title" => "Use \"name\" for the product's name".into(),
            "sku" | "id" | "slug" => "Remove this line: the folder name is the SKU".into(),
            "image" | "images" | "picture" | "pictures" | "photo" | "photos" | "gallery" => {
                "Remove this line: the gallery shows every image in the product's folder".into()
            }
            "description" | "text" => "Write the description below the second +++ line".into(),
            "currency" => "Remove this line: the currency is set in shop.toml".into(),
            _ => format!("Remove this line. The settings are: {}", KEYS.join(", ")),
        };
        self.report(line, message, help);
        None
    }

    fn read_value(&mut self, line: usize, key: &str, value: &Value, raw: &str) {
        let message = match (key, value) {
            ("name", Value::String(text)) if !text.trim().is_empty() => {
                self.name = Some(text.trim().to_owned());
                return;
            }
            ("name", Value::String(_)) => "The name is empty".to_owned(),
            ("price", Value::String(text)) => match price::parse(text.trim(), self.decimals) {
                Ok(amount) => {
                    self.price = Some(amount);
                    return;
                }
                Err(message) => message,
            },
            ("status", Value::String(text)) => {
                self.status = match text.as_str() {
                    "available" => Status::Available,
                    "sold" => Status::Sold,
                    "hidden" => Status::Hidden,
                    _ => {
                        let message = format!("\"{text}\" is not a status");
                        let help = self.fix(key, raw);
                        self.report(line, message, help);
                        return;
                    }
                };
                return;
            }
            ("order", Value::Integer(order)) => {
                self.order = Some(*order);
                return;
            }
            ("order", _) => "The order must be a whole number without quotes".to_owned(),
            _ => format!("The {key} must be in quotes"),
        };
        let help = self.fix(key, raw);
        self.report(line, message, help);
    }

    /// Shows the corrected line if the intended value is clear, or an example if it isn't.
    fn fix(&self, key: &str, raw: &str) -> String {
        let is_quoted = raw.starts_with(QUOTES);
        let raw = match raw.split_once('#') {
            Some((value, _comment)) if !is_quoted => value.trim(),
            _ => raw,
        };
        let text = unquote(raw);
        let value = match key {
            _ if text.is_empty() => None,
            "name" => Some(Value::String(text.to_owned()).to_string()),
            "price" => price::suggest(text, self.decimals).map(|price| format!("\"{price}\"")),
            "status" => closest(text, &STATUSES).map(|status| format!("\"{status}\"")),
            "order" => text.parse::<i64>().ok().map(|order| order.to_string()),
            _ => None,
        };
        match value {
            Some(value) => format!("Write it like this: {key} = {value}"),
            None if key == "status" => format!("Use one of: {}", STATUSES.join(", ")),
            None => format!("For example: {}", self.example(key)),
        }
    }

    fn example(&self, key: &str) -> String {
        match key {
            "name" => "name = \"Blue mug\"".into(),
            "price" if self.decimals == 0 => "price = \"2400\"".into(),
            "price" => format!("price = \"24.{:0<1$}\"", "", self.decimals),
            "status" => "status = \"available\"".into(),
            _ => "order = 10".into(),
        }
    }
}

/// Explains why a line isn't valid TOML.
fn describe_syntax(key: &str, setting: &Setting) -> String {
    let value = setting.value;
    let is_straight = |c: char| c == '"' || c == '\'';
    let is_curly = |c: char| QUOTES.contains(&c) && !is_straight(c);

    if value.is_empty() {
        format!("The {key} has no value")
    } else if !setting.has_equals {
        format!("There must be an = sign after \"{}\"", setting.key)
    } else if value.starts_with(is_curly) || value.ends_with(is_curly) {
        "The quotes must be straight (\"), not curly or angled".into()
    } else if value.starts_with(is_straight) != value.ends_with(is_straight)
        || value.chars().count() == 1 && value.starts_with(is_straight)
    {
        "A quote mark is missing".into()
    } else if key == "order" {
        "The order must be a whole number without quotes".into()
    } else if !value.starts_with(is_straight) {
        format!("The {key} must be in quotes")
    } else {
        "This line can't be read".into()
    }
}
