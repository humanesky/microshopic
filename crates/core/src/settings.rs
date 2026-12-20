use toml::{Table, Value};

use crate::{Problem, suggest::closest};

const QUOTES: [char; 9] = ['"', '\'', '“', '”', '„', '‘', '’', '«', '»'];

/// The settings that a file can have.
pub(crate) trait Fields {
    const KEYS: &'static [&'static str] = &[];
    /// What the keys are, for messages such as `There is no setting called "x"`.
    const KIND: &'static str = "setting called";
    /// What to do with a line that isn't a setting.
    const NOT_A_SETTING: &'static str;

    /// Returns the key if it's spelled exactly right.
    fn find(key: &str) -> Option<&'static str> {
        Self::KEYS.iter().copied().find(|known| *known == key)
    }

    /// Returns the key that a misspelled one most likely stands for.
    fn guess(key: &str) -> Option<&'static str> {
        closest(key, Self::KEYS)
    }

    /// What to call a setting in messages that start with "The".
    fn label(key: &str) -> String {
        key.to_owned()
    }

    /// Stores a value, or explains what's wrong with it.
    fn set(&mut self, key: &'static str, value: &Value) -> Result<(), String>;

    /// Drops a value that came from a misspelled setting, now that the right one was found.
    fn forget(&mut self, key: &str);

    /// The TOML value that `text` clearly stands for, if there is one.
    fn suggest(&self, key: &str, text: &str) -> Option<String>;

    /// A correct line for this setting.
    fn example(&self, key: &str) -> String;

    /// Lists what can be used, for settings with a fixed set of values.
    fn options(&self, _key: &str) -> Option<String> {
        None
    }

    /// What the value must be, for settings that aren't text in quotes.
    fn unquoted(_key: &str) -> Option<&'static str> {
        None
    }

    /// Help for an unknown setting that people are likely to try. `key` is in lower case.
    fn hint(_key: &str) -> Option<&'static str> {
        None
    }

    /// Help for any unknown setting. `key` is in lower case.
    fn unknown(key: &str) -> String {
        Self::hint(key).map_or_else(
            || {
                let keys = Self::KEYS.join(", ");
                format!("Remove this line. The settings are: {keys}")
            },
            str::to_owned,
        )
    }
}

/// Reads settings line by line.
///
/// Each line is parsed as its own TOML document, so one broken line can't hide problems in the
/// others and line numbers are always right.
pub(crate) struct Reader<F> {
    pub fields: F,
    pub problems: Vec<Problem>,
    /// Settings found so far and their lines, including ones with a broken value.
    seen: Vec<Seen>,
}

struct Seen {
    key: &'static str,
    line: usize,
    is_misspelled: bool,
}

impl<F: Fields> Reader<F> {
    pub fn new(fields: F) -> Self {
        Self {
            fields,
            problems: Vec::new(),
            seen: Vec::new(),
        }
    }

    fn report(&mut self, line: usize, message: impl Into<String>, help: impl Into<String>) {
        self.problems.push(Problem::new(line, message, help));
    }

    /// Reports `key` at `line` if it wasn't in the file.
    pub fn require(&mut self, key: &str, line: usize) {
        if !self.seen.iter().any(|seen| seen.key == key) {
            let help = format!("Add a line like this: {}", self.fields.example(key));
            self.report(line, format!("The {key} is missing"), help);
        }
    }

    /// The line that sets `key`, even if its value is broken.
    pub fn line_of(&self, key: &str) -> Option<usize> {
        let seen = self.seen.iter().find(|seen| seen.key == key);
        seen.map(|seen| seen.line)
    }

    pub fn read_line(&mut self, line: usize, text: &str) {
        let text = text.trim();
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
        let Some(setting) = split_setting(text, |key| F::find(key).is_some()) else {
            self.report(line, "This line is not a setting", F::NOT_A_SETTING);
            return;
        };
        let Some(key) = self.check_key(line, setting.key) else {
            return;
        };
        let is_misspelled = key != setting.key;

        // A misspelled setting is only a guess, so one that's spelled right always wins.
        if let Some(first) = self.seen.iter_mut().find(|seen| seen.key == key) {
            if is_misspelled {
                return;
            }
            if !first.is_misspelled {
                let message = format!(
                    "The {} is already set on line {}",
                    F::label(key),
                    first.line
                );
                self.report(line, message, "Remove one of the two lines");
                return;
            }
            first.line = line;
            first.is_misspelled = false;
            self.fields.forget(key);
        } else {
            self.seen.push(Seen {
                key,
                line,
                is_misspelled,
            });
        }

        let parsed = toml::from_str::<Table>(text)
            .ok()
            .and_then(|table| table.into_iter().next());
        let result = match parsed {
            Some((_, value)) => self.fields.set(key, &value),
            None => Err(describe_syntax(&F::label(key), &setting, F::unquoted(key))),
        };
        if let Err(message) = result {
            let help = self.fix(key, setting.value);
            self.report(line, message, help);
        }
    }

    /// Returns the setting that `key` stands for, reporting it if it's misspelled or unknown.
    fn check_key(&mut self, line: usize, key: &str) -> Option<&'static str> {
        if let Some(known) = F::find(key) {
            return Some(known);
        }
        let message = format!("There is no {} \"{key}\"", F::KIND);
        if let Some(known) = F::guess(key) {
            self.report(line, message, format!("Did you mean \"{known}\"?"));
            return Some(known);
        }
        self.report(line, message, F::unknown(&key.to_lowercase()));
        None
    }

    /// Shows the corrected line if the intended value is clear, or an example if it isn't.
    fn fix(&self, key: &str, raw: &str) -> String {
        let is_quoted = raw.starts_with(QUOTES);
        let raw = match raw.split_once('#') {
            Some((value, _comment)) if !is_quoted => value.trim(),
            _ => raw,
        };
        let text = unquote(raw);
        if !text.is_empty()
            && let Some(value) = self.fields.suggest(key, text)
        {
            return format!("Write it like this: {key} = {value}");
        }
        self.fields
            .options(key)
            .unwrap_or_else(|| format!("For example: {}", self.fields.example(key)))
    }
}

/// Returns the text in a value, without surrounding spaces.
pub(crate) fn as_text<'a>(key: &str, value: &'a Value) -> Result<&'a str, String> {
    match value.as_str().map(str::trim) {
        None => Err(format!("The {key} must be in quotes")),
        Some("") => Err(format!("The {key} is empty")),
        Some(text) => Ok(text),
    }
}

/// Writes text as a TOML value, choosing quotes that fit.
pub(crate) fn quote(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

pub(crate) struct Setting<'a> {
    pub key: &'a str,
    value: &'a str,
    has_equals: bool,
}

/// Splits `key = value`, and also `key: value` and `key value` if the key is a known one.
pub(crate) fn split_setting(line: &str, is_known: impl Fn(&str) -> bool) -> Option<Setting<'_>> {
    let is_known_in_any_case =
        |key: &str| is_known(key) || is_known(&key.to_lowercase()) || is_known(&key.to_uppercase());
    if let Some((key, value)) = line.split_once(':')
        && is_known_in_any_case(key.trim())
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
    is_known(key).then(|| Setting {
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

/// Explains why a line isn't valid TOML.
fn describe_syntax(key: &str, setting: &Setting, unquoted: Option<&str>) -> String {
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
    } else if let Some(kind) = unquoted {
        format!("The {key} must be {kind} without quotes")
    } else if !value.starts_with(is_straight) {
        format!("The {key} must be in quotes")
    } else {
        "This line can't be read".into()
    }
}
