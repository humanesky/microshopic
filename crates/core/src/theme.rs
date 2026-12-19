//! Themes: one Design Tokens file (<https://www.designtokens.org/tr/2025.10/format/>) that sets
//! colors, fonts and sizes, and becomes CSS custom properties.

use std::{collections::BTreeMap, fmt};

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::{Value, value::RawValue};

use crate::{
    Problem,
    font::{self, FontImport},
    suggest::closest,
};

const DEFAULT: &str = include_str!("../themes/default.tokens.json");

/// The themes that every shop can use, by name.
pub const BUILT_IN_THEMES: [(&str, &str); 3] = [
    ("default", DEFAULT),
    ("night", include_str!("../themes/night.tokens.json")),
    ("paper", include_str!("../themes/paper.tokens.json")),
];

/// Everything a theme can set. The names are part of the file format, so they must stay.
const TOKENS: [(&str, Kind); 16] = [
    ("color.background", Kind::Color),
    ("color.surface", Kind::Color),
    ("color.text", Kind::Color),
    ("color.muted", Kind::Color),
    ("color.link", Kind::Color),
    ("color.border", Kind::Color),
    ("color.control", Kind::Color),
    ("color.button", Kind::Color),
    ("color.button-text", Kind::Color),
    ("font.body", Kind::Fonts),
    ("font.heading", Kind::Fonts),
    ("font.heading-weight", Kind::Weight),
    ("font.line-height", Kind::LineHeight),
    ("space.base", Kind::Length { max: 48.0 }),
    ("radius.picture", Kind::Length { max: 10_000.0 }),
    ("radius.control", Kind::Length { max: 10_000.0 }),
];

/// Colors that are shown on top of each other, and the contrast that WCAG AA asks for.
const CONTRASTS: [(&str, &str, f64); 5] = [
    ("color.text", "color.background", 4.5),
    ("color.muted", "color.background", 4.5),
    ("color.link", "color.background", 4.5),
    ("color.button-text", "color.button", 4.5),
    ("color.control", "color.background", 3.0),
];

const WEIGHTS: [(&str, f64); 18] = [
    ("thin", 100.0),
    ("hairline", 100.0),
    ("extra-light", 200.0),
    ("ultra-light", 200.0),
    ("light", 300.0),
    ("normal", 400.0),
    ("regular", 400.0),
    ("book", 400.0),
    ("medium", 500.0),
    ("semi-bold", 600.0),
    ("demi-bold", 600.0),
    ("bold", 700.0),
    ("extra-bold", 800.0),
    ("ultra-bold", 800.0),
    ("black", 900.0),
    ("heavy", 900.0),
    ("extra-black", 950.0),
    ("ultra-black", 950.0),
];

/// A theme that can be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// A `:root` rule with a custom property for every token.
    pub css: String,
    pub fonts: Vec<FontImport>,
    /// Things that don't stop the build, such as colors that are hard to read.
    pub warnings: Vec<Problem>,
}

/// Parses a theme. Anything it doesn't set comes from the default theme. On failure, returns every
/// problem found.
pub fn parse_theme(source: &str) -> Result<Theme, Vec<Problem>> {
    let mut reader = Reader::new(DEFAULT);
    reader.read();
    let mut tokens = reader.tokens;
    for token in tokens.values_mut() {
        token.line = None;
    }

    let mut reader = Reader::new(source.strip_prefix('\u{feff}').unwrap_or(source));
    reader.read();
    tokens.append(&mut reader.tokens);
    let mut problems = reader.problems;
    for (path, token) in &tokens {
        let Some(line) = token.line else {
            continue;
        };
        let Some(content) = resolve(&tokens, path) else {
            problems.push(Problem::new(
                line,
                format!("{path} refers back to itself"),
                "Give one of the settings it refers to a value of its own",
            ));
            continue;
        };
        // The other setting can have a higher limit.
        if let (Some((_, Kind::Length { max })), Content::Length(number, unit)) =
            (find(path), content)
            && let Err(wrong) = check_length(*number, unit, max)
        {
            problems.push(Problem::new(
                line,
                format!("{path} {}", wrong.message),
                "Give it a value of its own, or refer to a smaller one",
            ));
        }
    }
    problems.sort_by_key(|problem| problem.line);
    if !problems.is_empty() {
        return Err(problems);
    }

    let mut warnings = check_contrast(&tokens);
    warnings.extend(font::check_use(&reader.fonts, &first_fonts(&tokens)));
    warnings.sort_by_key(|warning| warning.line);
    let mut fonts: Vec<FontImport> = Vec::new();
    for (_, import) in reader.fonts {
        if !fonts.iter().any(|font| font.url == import.url) {
            fonts.push(import);
        }
    }
    Ok(Theme {
        css: to_css(&tokens),
        fonts,
        warnings,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Color,
    Fonts,
    Weight,
    LineHeight,
    /// The limit is in pixels, with 16 pixels to a rem.
    Length {
        max: f64,
    },
}

impl Kind {
    /// What the format calls it.
    fn name(self) -> &'static str {
        match self {
            Self::Color => "color",
            Self::Fonts => "fontFamily",
            Self::Weight => "fontWeight",
            Self::LineHeight => "number",
            Self::Length { .. } => "dimension",
        }
    }

    fn example(self) -> &'static str {
        match self {
            Self::Color => "\"#faf7f0\"",
            Self::Fonts => "[\"Georgia\", \"serif\"]",
            Self::Weight => "600",
            Self::LineHeight => "1.6",
            Self::Length { .. } => "{ \"value\": 8, \"unit\": \"px\" }",
        }
    }
}

struct Token {
    /// `None` if it comes from the default theme.
    line: Option<usize>,
    content: Content,
}

enum Content {
    Alias(&'static str),
    Color([u8; 3]),
    Fonts(Vec<String>),
    Number(f64),
    Length(f64, &'static str),
}

type Tokens = BTreeMap<&'static str, Token>;

fn find(path: &str) -> Option<(&'static str, Kind)> {
    TOKENS.iter().copied().find(|(known, _)| *known == path)
}

/// Follows references to a value. Returns `None` if they go round in a circle.
fn resolve<'a>(tokens: &'a Tokens, path: &str) -> Option<&'a Content> {
    let mut content = &tokens.get(path)?.content;
    for _ in TOKENS {
        let Content::Alias(target) = content else {
            return Some(content);
        };
        content = &tokens.get(target)?.content;
    }
    None
}

fn color(tokens: &Tokens, path: &str) -> Option<[u8; 3]> {
    match resolve(tokens, path)? {
        Content::Color(color) => Some(*color),
        _ => None,
    }
}

/// The first choice of each font setting in the theme's own file.
fn first_fonts(tokens: &Tokens) -> Vec<(usize, &str)> {
    let fonts = tokens
        .values()
        .filter_map(|token| match (&token.content, token.line) {
            (Content::Fonts(fonts), Some(line)) => Some((line, fonts.first()?.as_str())),
            _ => None,
        });
    fonts.collect()
}

fn to_css(tokens: &Tokens) -> String {
    let is_dark = color(tokens, "color.background").is_some_and(|color| luminance(color) < 0.18);
    // Makes browsers draw menus, number fields and scroll bars to match.
    let scheme = if is_dark { "dark" } else { "light" };
    let mut css = format!(":root {{\n  color-scheme: {scheme};\n");
    for (path, _) in TOKENS {
        let value = match resolve(tokens, path) {
            Some(Content::Color(color)) => hex(*color),
            Some(Content::Fonts(fonts)) => font::to_css(fonts),
            Some(Content::Number(number)) => number.to_string(),
            Some(Content::Length(number, unit)) => format!("{number}{unit}"),
            Some(Content::Alias(_)) | None => continue,
        };
        css.push_str(&format!("  --{}: {value};\n", path.replace('.', "-")));
    }
    css.push_str("}\n");
    css
}

fn hex([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn check_contrast(tokens: &Tokens) -> Vec<Problem> {
    let check = |(front, back, needed): (&'static str, &'static str, f64)| {
        // Blame the theme's own line, not a color from the default theme.
        let line = |path| tokens.get(path).and_then(|token: &Token| token.line);
        let line = line(front).or_else(|| line(back))?;
        let (light, dark) = {
            let front = luminance(color(tokens, front)?);
            let back = luminance(color(tokens, back)?);
            (front.max(back), front.min(back))
        };
        let contrast = (light + 0.05) / (dark + 0.05);
        // Rounded down, so a contrast just below the limit isn't shown as being at the limit.
        let shown = (contrast * 10.0).floor() / 10.0;
        (contrast < needed).then(|| {
            Problem::new(
                line,
                format!("{front} is hard to see on {back}: the contrast is {shown:.1}"),
                format!(
                    "Make one of them darker or lighter, until the contrast is at least {needed}"
                ),
            )
        })
    };
    CONTRASTS.into_iter().filter_map(check).collect()
}

/// Relative luminance as WCAG defines it.
fn luminance(color: [u8; 3]) -> f64 {
    let [red, green, blue] = color.map(|part| {
        let part = f64::from(part) / 255.0;
        if part <= 0.04045 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// A JSON object whose values still point into the source, so their lines can be found.
pub(crate) struct Object<'a>(pub Vec<(String, &'a RawValue)>);

impl<'de: 'a, 'a> Deserialize<'de> for Object<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entries;
        impl<'de> Visitor<'de> for Entries {
            type Value = Object<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("an object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    entries.push(entry);
                }
                Ok(Object(entries))
            }
        }
        deserializer.deserialize_map(Entries)
    }
}

pub(crate) struct Reader<'a> {
    source: &'a str,
    tokens: Tokens,
    /// Imported fonts and their lines.
    pub fonts: Vec<(usize, FontImport)>,
    pub problems: Vec<Problem>,
}

impl<'a> Reader<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            tokens: Tokens::new(),
            fonts: Vec::new(),
            problems: Vec::new(),
        }
    }

    pub fn line(&self, raw: &RawValue) -> usize {
        let offset = raw.get().as_ptr() as usize - self.source.as_ptr() as usize;
        let before = self.source.bytes().take(offset);
        before.filter(|byte| *byte == b'\n').count() + 1
    }

    pub fn report(&mut self, raw: &RawValue, message: impl Into<String>, help: impl Into<String>) {
        let line = self.line(raw);
        self.problems.push(Problem::new(line, message, help));
    }

    fn read(&mut self) {
        match serde_json::from_str::<&RawValue>(self.source) {
            Ok(root) => self.read_group("", None, root),
            Err(error) if error.is_eof() => self.problems.push(Problem::new(
                error.line().max(1),
                "The file ends too early",
                "Each { needs a } and each [ needs a ]. Check that the whole file was copied",
            )),
            Err(error) => self.problems.push(Problem::new(
                error.line().max(1),
                "This isn't valid JSON",
                "Look at this line and the one above it. Usually a comma or a quote mark is \
                 missing, or there is a comma after the last item. Notes aren't allowed in JSON",
            )),
        }
    }

    /// Reads the entries of an object, and reports ones that are there twice.
    pub fn entries(&mut self, name: &str, raw: &'a RawValue) -> Vec<(String, &'a RawValue)> {
        let Ok(Object(entries)) = serde_json::from_str(raw.get()) else {
            self.report(
                raw,
                format!("{name} must be a group in curly brackets"),
                "Put { before it and } after it",
            );
            return Vec::new();
        };
        let mut kept: Vec<(String, &RawValue)> = Vec::new();
        for (key, value) in entries {
            if let Some((_, first)) = kept.iter().find(|(known, _)| *known == key) {
                let message = format!("\"{key}\" is already set on line {}", self.line(first));
                self.report(value, message, "Remove one of the two, or combine them");
            } else {
                kept.push((key, value));
            }
        }
        kept
    }

    fn read_group(&mut self, group: &str, kind: Option<&str>, raw: &'a RawValue) {
        let name = if group.is_empty() { "A theme" } else { group };
        let entries = self.entries(name, raw);
        let own_kind = self.read_kind(&entries);
        let kind = own_kind.as_deref().or(kind);
        for (key, value) in entries {
            if key.starts_with('$') {
                self.read_property(group, &key, value);
                continue;
            }
            let path = if group.is_empty() {
                key
            } else {
                format!("{group}.{key}")
            };
            if let Some((path, expected)) = find(&path) {
                self.read_token(path, expected, kind, value);
            } else if group.is_empty() && groups().contains(&path.as_str()) {
                self.read_group(&path, kind, value);
            } else {
                self.report(
                    value,
                    format!("A theme can't set \"{path}\""),
                    suggest_path(&path, group),
                );
            }
        }
    }

    fn read_kind(&mut self, entries: &[(String, &'a RawValue)]) -> Option<String> {
        let (_, raw) = entries.iter().find(|(key, _)| key == "$type")?;
        let kind = serde_json::from_str(raw.get()).ok();
        if kind.is_none() {
            self.report(
                raw,
                "The $type must be in quotes",
                "For example: \"$type\": \"color\"",
            );
        }
        kind
    }

    /// Reads a property of a group that the format defines.
    fn read_property(&mut self, group: &str, key: &str, raw: &'a RawValue) {
        match key {
            "$type" | "$description" | "$deprecated" | "$schema" => {}
            "$extensions" if group.is_empty() => font::read_extensions(self, raw),
            "$extensions" => {}
            "$value" => self.report(
                raw,
                "A group of settings can't have a $value",
                format!("Set one of these instead: {}", list(group)),
            ),
            _ => self.report_property(key, raw),
        }
    }

    fn report_property(&mut self, key: &str, raw: &RawValue) {
        let known = ["$value", "$type", "$description", "$extensions"];
        let help = closest(key, &known).map_or_else(
            || "Remove it, and write the value itself instead".to_owned(),
            |known| format!("Did you mean \"{known}\"?"),
        );
        self.report(raw, format!("Themes can't use \"{key}\""), help);
    }

    fn read_token(
        &mut self,
        path: &'static str,
        kind: Kind,
        group_kind: Option<&str>,
        raw: &'a RawValue,
    ) {
        let name = path.rsplit('.').next().unwrap_or(path);
        if !raw.get().starts_with('{') {
            let value = self
                .read_value(kind, raw)
                .map_or(kind.example(), |_| raw.get());
            let value = value.to_owned();
            self.report(
                raw,
                format!("The value of {path} must be inside a $value"),
                format!("Write it like this: \"{name}\": {{ \"$value\": {value} }}"),
            );
            return;
        }
        let entries = self.entries(path, raw);
        let own_kind = self.read_kind(&entries);
        // The format wants a $type, but here the name already says what it is.
        let found_kind = own_kind.as_deref().or(group_kind);
        if let Some(found) = found_kind
            && found != kind.name()
        {
            let own = entries.iter().find(|(key, _)| key == "$type");
            self.report(
                own.map_or(raw, |(_, own)| own),
                format!("The $type of {path} can't be \"{found}\""),
                format!("Write it like this: \"$type\": \"{}\"", kind.name()),
            );
        }
        let mut value = None;
        for (key, raw) in entries {
            match key.as_str() {
                "$value" => value = Some(raw),
                "$type" | "$description" | "$deprecated" | "$extensions" => {}
                _ if key.starts_with('$') => self.report_property(&key, raw),
                _ => self.report(
                    raw,
                    format!("\"{key}\" can't be inside {path}"),
                    format!(
                        "Set the value like this: \"{name}\": {{ \"$value\": {} }}",
                        kind.example()
                    ),
                ),
            }
        }
        let Some(value) = value else {
            let help = format!("For example: \"$value\": {}", kind.example());
            self.report(raw, format!("{path} has no $value"), help);
            return;
        };
        match self.read_value(kind, value) {
            Ok(content) => {
                let line = Some(self.line(value));
                self.tokens.insert(path, Token { line, content });
            }
            Err(wrong) => {
                let help = match wrong.value {
                    Some(value) => format!("Write it like this: \"$value\": {value}"),
                    None => format!("For example: \"$value\": {}", kind.example()),
                };
                self.report(value, format!("{path} {}", wrong.message), help);
            }
        }
    }

    fn read_value(&self, kind: Kind, raw: &RawValue) -> Result<Content, Wrong> {
        let Ok(value) = serde_json::from_str::<Value>(raw.get()) else {
            return Err(Wrong::new("has a value that can't be read"));
        };
        if let Some(target) = value.as_str().and_then(|text| text.strip_prefix('{')) {
            return read_alias(kind, target.strip_suffix('}').unwrap_or(target));
        }
        match kind {
            Kind::Color => read_color(&value).map(Content::Color),
            Kind::Fonts => font::read_list(&value).map(Content::Fonts),
            Kind::Weight => read_weight(&value).map(Content::Number),
            Kind::LineHeight => read_line_height(&value).map(Content::Number),
            Kind::Length { max } => read_length(&value, max),
        }
    }
}

/// Why a value can't be used.
pub(crate) struct Wrong {
    /// Follows the name of the setting.
    message: String,
    /// What was clearly meant, as JSON.
    value: Option<String>,
}

impl Wrong {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            value: None,
        }
    }

    pub fn meant(message: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            value: Some(value.into()),
        }
    }
}

fn groups() -> Vec<&'static str> {
    let mut groups: Vec<&str> = TOKENS
        .iter()
        .filter_map(|(path, _)| Some(path.split_once('.')?.0))
        .collect();
    groups.dedup();
    groups
}

/// The settings in a group, or all groups if it's empty.
fn list(group: &str) -> String {
    let in_group = |path: &&str| path.split('.').next() == Some(group);
    let paths: Vec<&str> = TOKENS.iter().map(|(path, _)| *path).collect();
    let paths: Vec<&str> = paths.into_iter().filter(in_group).collect();
    if paths.is_empty() {
        groups().join(", ")
    } else {
        paths.join(", ")
    }
}

fn suggest_path(path: &str, group: &str) -> String {
    let known: Vec<&str> = if group.is_empty() {
        groups()
    } else {
        TOKENS.iter().map(|(path, _)| *path).collect()
    };
    closest(path, &known).map_or_else(
        || format!("Remove it. You can set: {}", list(group)),
        |known| format!("Did you mean \"{known}\"?"),
    )
}

fn read_alias(kind: Kind, target: &str) -> Result<Content, Wrong> {
    let target = target.trim();
    let same_kind = || {
        let same = TOKENS
            .iter()
            .filter(|(_, other)| other.name() == kind.name());
        same.map(|(path, _)| *path).collect::<Vec<_>>()
    };
    let Some((path, found)) = find(target) else {
        let message = format!("refers to \"{target}\", which isn't a theme setting");
        return Err(match closest(target, &same_kind()) {
            Some(path) => Wrong::meant(message, format!("\"{{{path}}}\"")),
            None => Wrong::new(message),
        });
    };
    if found.name() != kind.name() {
        return Err(Wrong::new(format!(
            "refers to {path}, which is another kind of value"
        )));
    }
    Ok(Content::Alias(path))
}

fn read_color(value: &Value) -> Result<[u8; 3], Wrong> {
    const MESSAGE: &str = "must be a color that starts with #";
    if let Some(text) = value.as_str() {
        let text = text.trim();
        return match (text.starts_with('#'), from_hex(text)) {
            (true, Some(color)) => Ok(color),
            (false, Some(color)) => Err(Wrong::meant(MESSAGE, format!("\"{}\"", hex(color)))),
            (true, None) if matches!(text.chars().count(), 5 | 9) && text.is_ascii() => {
                Err(Wrong::new("can't be see-through, so it needs 6 digits"))
            }
            (_, None) => Err(Wrong::new(MESSAGE)),
        };
    }
    let Some(space) = value.get("colorSpace").and_then(Value::as_str) else {
        return Err(Wrong::new(MESSAGE));
    };
    if value
        .get("alpha")
        .is_some_and(|alpha| alpha.as_f64() != Some(1.0))
    {
        return Err(Wrong::new("can't be see-through"));
    }
    if space != "srgb" {
        // Design tools add this for software that only knows the usual colors.
        let hex = value.get("hex").and_then(Value::as_str);
        return hex.and_then(from_hex).ok_or_else(|| {
            Wrong::new(format!(
                "uses the color space \"{space}\", which needs a \"hex\" color too"
            ))
        });
    }
    let parts = value.get("components").and_then(Value::as_array);
    let parts: Option<Vec<u8>> = parts.and_then(|parts| {
        let parts = parts.iter().map(|part| {
            let part = if part == "none" { 0.0 } else { part.as_f64()? };
            // The range check makes the conversion safe.
            (0.0..=1.0)
                .contains(&part)
                .then(|| (part * 255.0).round() as u8)
        });
        parts.collect()
    });
    parts
        .and_then(|parts| parts.try_into().ok())
        .ok_or_else(|| Wrong::new("needs three \"components\" from 0 to 1"))
}

/// Reads `#abc` and `#aabbcc`, also without the `#`.
fn from_hex(text: &str) -> Option<[u8; 3]> {
    let text = text.strip_prefix('#').unwrap_or(text);
    let digits: Option<Vec<u32>> = text.chars().map(|c| c.to_digit(16)).collect();
    let parts = match digits?.as_slice() {
        [r, g, b] => [r * 17, g * 17, b * 17],
        [r1, r2, g1, g2, b1, b2] => [r1 * 16 + r2, g1 * 16 + g2, b1 * 16 + b2],
        _ => return None,
    };
    Some(parts.map(|part| part as u8))
}

fn read_weight(value: &Value) -> Result<f64, Wrong> {
    const MESSAGE: &str = "must be a number from 1 to 1000, or a name such as \"bold\"";
    let by_name = |name: &str| {
        let mut weights = WEIGHTS.iter();
        weights.find(|(known, _)| *known == name).copied()
    };
    let is_weight = |number: &f64| (1.0..=1000.0).contains(number);
    if let Some(text) = value.as_str() {
        if let Some((_, weight)) = by_name(text) {
            return Ok(weight);
        }
        let text = text.trim().to_lowercase();
        if let Some((name, _)) = by_name(&text) {
            return Err(Wrong::meant(MESSAGE, format!("\"{name}\"")));
        }
        return Err(match text.parse().ok().filter(is_weight) {
            Some(number) => Wrong::meant("must be a number without quotes", number.to_string()),
            None => Wrong::new(MESSAGE),
        });
    }
    value
        .as_f64()
        .filter(is_weight)
        .ok_or_else(|| Wrong::new(MESSAGE))
}

fn read_line_height(value: &Value) -> Result<f64, Wrong> {
    let is_fine = |number: &f64| (1.0..=3.0).contains(number);
    if let Some(number) = value.as_f64().filter(is_fine) {
        return Ok(number);
    }
    let text = value.as_str().and_then(|text| text.trim().parse().ok());
    Err(match text.filter(is_fine) {
        Some(number) => Wrong::meant("must be a number without quotes", number.to_string()),
        None => Wrong::new("must be a number from 1 to 3"),
    })
}

const LENGTH: &str = "needs a \"value\" and a \"unit\", which is \"px\" or \"rem\"";

/// `max` is in pixels.
fn check_length(number: f64, unit: &str, max: f64) -> Result<(f64, &'static str), Wrong> {
    let (unit, max) = match unit {
        "px" => ("px", max),
        "rem" => ("rem", max / 16.0),
        _ => return Err(Wrong::new(LENGTH)),
    };
    if (0.0..=max).contains(&number) {
        Ok((number, unit))
    } else {
        Err(Wrong::new(format!("must be from 0 to {max} {unit}")))
    }
}

fn read_length(value: &Value, max: f64) -> Result<Content, Wrong> {
    if let Some(number) = value.get("value").and_then(Value::as_f64) {
        let unit = value
            .get("unit")
            .and_then(Value::as_str)
            .unwrap_or_default();
        return check_length(number, unit, max).map(|(number, unit)| Content::Length(number, unit));
    }
    // "8px" was right in older versions of the format.
    let text = match value {
        Value::Number(number) => format!("{number}px"),
        Value::String(text) => text.trim().to_lowercase(),
        _ => return Err(Wrong::new(LENGTH)),
    };
    let digits = text.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let unit = text.strip_prefix(digits).unwrap_or_default();
    let Ok(number) = digits.trim().parse() else {
        return Err(Wrong::new(LENGTH));
    };
    let (number, unit) = check_length(number, unit, max)?;
    Err(Wrong::meant(
        LENGTH,
        format!("{{ \"value\": {number}, \"unit\": \"{unit}\" }}"),
    ))
}
