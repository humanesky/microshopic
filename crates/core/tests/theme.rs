#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // Clippy only exempts #[test] functions.

use microshopic_core::{Problem, Theme, parse_theme};

const CUSTOM: &str = include_str!("../../../template/themes/_custom.tokens.json");
const DEFAULT: &str = include_str!("../../../template/themes/default.tokens.json");
const NIGHT: &str = include_str!("../../../template/themes/night.tokens.json");
const PAPER: &str = include_str!("../../../template/themes/paper.tokens.json");

fn theme(source: &str) -> Theme {
    parse_theme(source).unwrap_or_else(|problems| panic!("{source}\n{problems:?}"))
}

/// The CSS for one setting, in a theme that sets only that.
fn css(group: &str, name: &str, value: &str) -> String {
    let source = format!("{{ \"{group}\": {{ \"{name}\": {{ \"$value\": {value} }} }} }}");
    let css = theme(&source).css;
    let start = format!("--{group}-{name}: ");
    let line = css
        .lines()
        .find_map(|line| line.trim().strip_prefix(&start));
    line.unwrap().trim_end_matches(';').to_owned()
}

#[track_caller]
fn assert_problems(source: &str, expected: &[(usize, &str, &str)]) {
    let problems = parse_theme(source).expect_err(source);
    assert_found(&problems, expected);
}

#[track_caller]
fn assert_found(problems: &[Problem], expected: &[(usize, &str, &str)]) {
    let found: Vec<(usize, &str, &str)> = problems
        .iter()
        .map(|p| (p.line, p.message.as_str(), p.help.as_str()))
        .collect();
    assert_eq!(found, expected);
}

/// Expects one problem with a value. If the help shows a fix, the fix has to work.
#[track_caller]
fn assert_value(group: &str, name: &str, value: &str, message: &str, help: &str) {
    let source =
        |value: &str| format!("{{\n\"{group}\": {{\n\"{name}\": {{\n\"$value\": {value}\n}} }} }}");
    let message = format!("{group}.{name} {message}");
    assert_problems(&source(value), &[(4, &message, help)]);
    let (_, fixed) = help.split_once("\"$value\": ").unwrap();
    theme(&source(fixed));
}

#[test]
fn themes_of_new_shops_set_everything_and_are_easy_to_read() {
    // The default has no web fonts, because it's also the look of shops that didn't choose one.
    for (source, fonts) in [(CUSTOM, 2), (DEFAULT, 0), (NIGHT, 2), (PAPER, 2)] {
        let theme = theme(source);
        assert_eq!(theme.warnings, [], "{source}");
        assert_eq!(theme.fonts.len(), fonts, "{source}");
        let settings = theme.css.matches("  --").count();
        assert_eq!(source.matches("\"$value\"").count(), settings, "{source}");
    }
}

#[test]
fn the_start_for_a_custom_theme_explains_every_setting() {
    let settings = CUSTOM.lines().filter(|line| line.contains("\"$value\""));
    for line in settings {
        assert!(line.contains("\"$description\""), "{line}");
    }
}

#[test]
fn settings_that_are_not_in_a_theme_come_from_the_default() {
    let default = theme("{}");
    let theme = theme(r##"{ "color": { "text": { "$value": "#000" } } }"##);
    assert!(theme.css.contains("--color-text: #000000;"));
    // It refers to the text color, so it follows along.
    assert!(theme.css.contains("--color-link: #000000;"));
    let shared = |css: &str| {
        let lines = css.lines().filter(|line| !line.contains("#"));
        lines.map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!(shared(&theme.css), shared(&default.css));
}

#[test]
fn reads_every_kind_of_value() {
    for (group, name, value, expected) in [
        ("color", "text", r##""#ABC""##, "#aabbcc"),
        (
            "color",
            "text",
            r##"{ "colorSpace": "srgb", "components": [1, 0.5, "none"], "alpha": 1 }"##,
            "#ff8000",
        ),
        (
            "color",
            "text",
            r##"{ "colorSpace": "oklch", "components": [0, 0, 0], "hex": "#010203" }"##,
            "#010203",
        ),
        ("color", "link", r##""{color.muted}""##, "#5d5d59"),
        ("font", "body", r#""Georgia""#, "\"Georgia\""),
        (
            "font",
            "body",
            r#"["Gill Sans", "ui-serif", "serif"]"#,
            "\"Gill Sans\", ui-serif, serif",
        ),
        ("font", "heading-weight", "\"semi-bold\"", "600"),
        ("font", "heading-weight", "350", "350"),
        ("font", "line-height", "1.75", "1.75"),
        (
            "space",
            "base",
            r#"{ "value": 1.25, "unit": "rem" }"#,
            "1.25rem",
        ),
        (
            "radius",
            "control",
            r#"{ "value": 0, "unit": "px" }"#,
            "0px",
        ),
    ] {
        assert_eq!(css(group, name, value), expected, "{value}");
    }
}

#[test]
fn accepts_what_design_tools_add() {
    let theme = theme(
        r##"{
  "$schema": "https://example.com/schema.json",
  "$description": "A theme",
  "$extensions": { "com.figma": { "a": [1] } },
  "color": {
    "$type": "color",
    "$description": "Colors",
    "$extensions": { "x": 1 },
    "text": { "$type": "color", "$value": "#000000", "$description": "Text", "$deprecated": false, "$extensions": {} }
  }
}"##,
    );
    assert_eq!(theme.warnings, []);
}

#[test]
fn dark_themes_tell_the_browser() {
    assert!(theme("{}").css.contains("color-scheme: light;"));
    assert!(theme(NIGHT).css.contains("color-scheme: dark;"));
}

#[test]
fn explains_broken_values() {
    const COLOR: &str = "must be a color that starts with #";
    const EXAMPLE: &str = "For example: \"$value\": \"#faf7f0\"";
    for (value, message, help) in [
        (
            "\"fff\"",
            COLOR,
            "Write it like this: \"$value\": \"#ffffff\"",
        ),
        ("\"red\"", COLOR, EXAMPLE),
        ("\"rgb(0, 0, 0)\"", COLOR, EXAMPLE),
        ("\"#ffé\"", COLOR, EXAMPLE),
        ("\"#12345\"", COLOR, EXAMPLE),
        ("5", COLOR, EXAMPLE),
        ("null", COLOR, EXAMPLE),
        ("[]", COLOR, EXAMPLE),
        (
            "\"#ffffff80\"",
            "can't be see-through, so it needs 6 digits",
            EXAMPLE,
        ),
        (
            r#"{ "colorSpace": "srgb", "components": [0, 0, 0], "alpha": 0.5 }"#,
            "can't be see-through",
            EXAMPLE,
        ),
        (
            r#"{ "colorSpace": "srgb", "components": [250, 0, 0] }"#,
            "needs three \"components\" from 0 to 1",
            EXAMPLE,
        ),
        (
            r#"{ "colorSpace": "srgb", "components": [0, 0] }"#,
            "needs three \"components\" from 0 to 1",
            EXAMPLE,
        ),
        (
            r#"{ "colorSpace": "oklch", "components": [0, 0, 0] }"#,
            "uses the color space \"oklch\", which needs a \"hex\" color too",
            EXAMPLE,
        ),
        (
            "\"{color.mutd}\"",
            "refers to \"color.mutd\", which isn't a theme setting",
            "Write it like this: \"$value\": \"{color.muted}\"",
        ),
        (
            "\"{palette.sand}\"",
            "refers to \"palette.sand\", which isn't a theme setting",
            EXAMPLE,
        ),
        (
            "\"{font.body}\"",
            "refers to font.body, which is another kind of value",
            EXAMPLE,
        ),
    ] {
        assert_value("color", "text", value, message, help);
    }

    let list = "For example: \"$value\": [\"Georgia\", \"serif\"]";
    for (value, message, help) in [
        (
            "\"Georgia, 'Gill Sans', serif\"",
            "has several fonts, so it must be a list",
            "Write it like this: \"$value\": [\"Georgia\", \"Gill Sans\", \"serif\"]",
        ),
        ("[]", "must be a font name, or a list of them", list),
        ("[1]", "must be a font name, or a list of them", list),
        (
            r#"["x\"; } body { color: red"]"#,
            "has the font name \"x\"; } body { color: red\", but names can only have letters, \
             numbers, spaces and -",
            list,
        ),
    ] {
        assert_value("font", "body", value, message, help);
    }

    const WEIGHT: &str = "must be a number from 1 to 1000, or a name such as \"bold\"";
    for (value, message, help) in [
        (
            "\"700\"",
            "must be a number without quotes",
            "Write it like this: \"$value\": 700",
        ),
        (
            "\"Bold\"",
            WEIGHT,
            "Write it like this: \"$value\": \"bold\"",
        ),
        ("0", WEIGHT, "For example: \"$value\": 600"),
        ("\"wide\"", WEIGHT, "For example: \"$value\": 600"),
        (
            "1e999",
            "has a value that can't be read",
            "For example: \"$value\": 600",
        ),
    ] {
        assert_value("font", "heading-weight", value, message, help);
    }

    for (value, message, help) in [
        (
            "\"1.5\"",
            "must be a number without quotes",
            "Write it like this: \"$value\": 1.5",
        ),
        (
            "24",
            "must be a number from 1 to 3",
            "For example: \"$value\": 1.6",
        ),
    ] {
        assert_value("font", "line-height", value, message, help);
    }

    const LENGTH: &str = "needs a \"value\" and a \"unit\", which is \"px\" or \"rem\"";
    let example = "For example: \"$value\": { \"value\": 8, \"unit\": \"px\" }";
    for (value, message, help) in [
        (
            "\"0.5 rem\"",
            LENGTH,
            "Write it like this: \"$value\": { \"value\": 0.5, \"unit\": \"rem\" }",
        ),
        (
            "12",
            LENGTH,
            "Write it like this: \"$value\": { \"value\": 12, \"unit\": \"px\" }",
        ),
        ("\"1em\"", LENGTH, example),
        ("\"big\"", LENGTH, example),
        (r#"{ "value": 8 }"#, LENGTH, example),
        (r#"{ "value": "8", "unit": "px" }"#, LENGTH, example),
        (
            r#"{ "value": -1, "unit": "px" }"#,
            "must be from 0 to 48 px",
            example,
        ),
        (
            r#"{ "value": 16, "unit": "rem" }"#,
            "must be from 0 to 3 rem",
            example,
        ),
    ] {
        assert_value("space", "base", value, message, help);
    }
}

#[test]
fn reports_every_problem_with_its_line() {
    assert_problems(
        r##"{
  "colors": { "text": { "$value": "#000000" } },
  "shadow": {},
  "color": {
    "$type": "colour",
    "txt": { "$value": "#000000" },
    "accent": { "$value": "#000000" },
    "text": "#222222",
    "muted": {
      "$type": "color",
      "$valeu": "#555555"
    },
    "link": { "$type": "color", "value": "#000000", "$value": "#000000" }
  },
  "font": { "$type": "fontFamily", "heading-weight": { "$value": 700 } },
  "radius": { "$value": { "value": 8, "unit": "px" } },
  "space": 4
}"##,
        &[
            (2, "A theme can't set \"colors\"", "Did you mean \"color\"?"),
            (
                3,
                "A theme can't set \"shadow\"",
                "Remove it. You can set: color, font, space, radius",
            ),
            (
                6,
                "A theme can't set \"color.txt\"",
                "Did you mean \"color.text\"?",
            ),
            (
                7,
                "A theme can't set \"color.accent\"",
                "Remove it. You can set: color.background, color.surface, color.text, \
                 color.muted, color.link, color.border, color.control, color.button, \
                 color.button-text",
            ),
            (
                8,
                "The value of color.text must be inside a $value",
                "Write it like this: \"text\": { \"$value\": \"#222222\" }",
            ),
            (
                9,
                "color.muted has no $value",
                "For example: \"$value\": \"#faf7f0\"",
            ),
            (
                11,
                "Themes can't use \"$valeu\"",
                "Did you mean \"$value\"?",
            ),
            (
                13,
                "\"value\" can't be inside color.link",
                "Set the value like this: \"link\": { \"$value\": \"#faf7f0\" }",
            ),
            (
                15,
                "The $type of font.heading-weight can't be \"fontFamily\"",
                "Write it like this: \"$type\": \"fontWeight\"",
            ),
            (
                16,
                "A group of settings can't have a $value",
                "Set one of these instead: radius.picture, radius.control",
            ),
            (
                17,
                "space must be a group in curly brackets",
                "Put { before it and } after it",
            ),
        ],
    );
}

#[test]
fn a_wrong_type_for_a_group_is_reported() {
    let source =
        "{ \"color\": {\n\"$type\": \"colour\",\n\"text\": { \"$value\": \"#000000\" } } }";
    assert_problems(
        source,
        &[(
            3,
            "The $type of color.text can't be \"colour\"",
            "Write it like this: \"$type\": \"color\"",
        )],
    );
}

#[test]
fn explains_broken_json() {
    const HELP: &str = "Look at this line and the one above it. Usually a comma or a quote mark \
                        is missing, or there is a comma after the last item. Notes aren't \
                        allowed in JSON";
    const INVALID: &str = "This isn't valid JSON";
    for (source, line) in [
        ("{\n\"color\": {},\n}", 3),
        ("{\n\"color\": {}\n\"font\": {} }", 3),
        ("{\n// Note\n}", 2),
        ("{\n“color”: {} }", 2),
        ("{}\n{}", 2),
    ] {
        assert_problems(source, &[(line, INVALID, HELP)]);
    }
    for source in ["", "{\n\"color\": {"] {
        let problems = parse_theme(source).unwrap_err();
        assert_eq!(problems[0].message, "The file ends too early", "{source}");
    }
    let problems = parse_theme("[]").unwrap_err();
    assert_eq!(
        problems[0].message,
        "A theme must be a group in curly brackets"
    );
    let deep = format!(
        "{{ \"color\": {{ \"text\": {{ \"$value\": {}{} }} }} }}",
        "[".repeat(5000),
        "]".repeat(5000)
    );
    assert_eq!(parse_theme(&deep).unwrap_err().len(), 1);
}

#[test]
fn reports_settings_that_are_there_twice() {
    assert_problems(
        "{\n\"color\": { \"text\": { \"$value\": \"#000000\" } },\n\"color\": {}\n}",
        &[(
            3,
            "\"color\" is already set on line 2",
            "Remove one of the two, or combine them",
        )],
    );
}

#[test]
fn reports_references_that_go_in_a_circle() {
    const HELP: &str = "Give one of the settings it refers to a value of its own";
    assert_problems(
        "{ \"color\": {\n\"text\": { \"$value\": \"{color.muted}\" },\n\"muted\": { \"$value\": \"{color.text}\" } } }",
        &[
            (2, "color.text refers back to itself", HELP),
            (3, "color.muted refers back to itself", HELP),
        ],
    );
    // The default link color refers to the text color.
    let source = "{ \"color\": { \"text\": { \"$value\": \"{color.link}\" } } }";
    assert_problems(source, &[(1, "color.text refers back to itself", HELP)]);
}

#[test]
fn warns_about_colors_that_are_hard_to_read() {
    let theme = theme(
        "{ \"color\": {\n\"background\": { \"$value\": \"#ffffff\" },\n\"muted\": { \"$value\": \"#777777\" } } }",
    );
    assert_found(
        &theme.warnings,
        &[(
            3,
            "color.muted is hard to see on color.background: the contrast is 4.4",
            "Make one of them darker or lighter, until the contrast is at least 4.5",
        )],
    );
}

fn with_fonts(imports: &str, body: &str) -> String {
    format!(
        "{{\n\"$extensions\": {{ \"microshopic\": {{ \"importFonts\":\n{imports} }} }},\n\
         \"font\": {{ \"body\": {{ \"$value\": \"{body}\" }} }} }}"
    )
}

#[test]
fn imports_fonts() {
    let import = r#"{ "name": "Fraunces", "url": "https://fonts.googleapis.com/css2?family=Fraunces:wght@600;800&display=swap" }"#;
    let twice = with_fonts(&format!("[{import}, {import}]"), "Fraunces");
    let theme = theme(&twice);
    assert_eq!(theme.warnings, []);
    assert_eq!(theme.fonts.len(), 1);
    let font = &theme.fonts[0];
    assert_eq!(
        (font.style_host, font.file_host),
        ("fonts.googleapis.com", "fonts.gstatic.com")
    );
}

#[test]
fn warns_about_fonts_that_do_not_match() {
    let source = with_fonts(
        r#"[{ "name": "Fraunces", "url": "https://fonts.bunny.net/css?family=fraunces:600" }]"#,
        "Inter",
    );
    assert_found(
        &theme(&source).warnings,
        &[
            (
                3,
                "The font \"Fraunces\" is imported but not used",
                "Put its name first in font.body or font.heading, or remove the import",
            ),
            (
                4,
                "Most customers don't have the font \"Inter\"",
                "Add it to importFonts with exactly this name, or they will see another font",
            ),
        ],
    );
}

#[test]
fn only_safe_font_addresses_are_allowed() {
    for (url, message) in [
        (
            "http://fonts.googleapis.com/css2?family=A",
            "The address of a font must start with https://",
        ),
        (
            "https://fonts.google.com/specimen/Inter",
            "Fonts can only come from fonts.googleapis.com or fonts.bunny.net",
        ),
        (
            "https://example.com/css",
            "Fonts can only come from fonts.googleapis.com or fonts.bunny.net",
        ),
        (
            "https://fonts.googleapis.com@example.com/css",
            "Fonts can only come from fonts.googleapis.com or fonts.bunny.net",
        ),
        (
            "https://fonts.googleapis.com.example.com/css",
            "Fonts can only come from fonts.googleapis.com or fonts.bunny.net",
        ),
        (
            "https://fonts.googleapis.com",
            "This isn't the address of a font's stylesheet",
        ),
        (
            "https://fonts.googleapis.com/css2?family=A&amp;display=swap",
            "The address of this font has \"&amp;\" in it",
        ),
        (
            "https://fonts.googleapis.com/css2?family=Open Sans",
            "The address of this font has a character that can't be used",
        ),
        (
            "https://fonts.googleapis.com/css2?a='><script>",
            "The address of this font has a character that can't be used",
        ),
    ] {
        let source = with_fonts(
            &format!("[{{ \"name\": \"A\",\n\"url\": \"{url}\" }}]"),
            "Arial",
        );
        let problems = parse_theme(&source).expect_err(url);
        assert_eq!(problems.len(), 1, "{url}");
        assert_eq!(
            (problems[0].line, problems[0].message.as_str()),
            (4, message),
            "{url}"
        );
    }
}

#[test]
fn explains_broken_imports() {
    const FONT: &str = r#"{ "name": "A", "url": "https://fonts.bunny.net/css?family=a" }"#;
    for (imports, message) in [
        (
            FONT.to_owned(),
            "importFonts must be a list in square brackets",
        ),
        (
            format!("[{}]", [FONT; 4].join(",")),
            "A theme can import at most 3 fonts",
        ),
        (
            "[\"A\"]".to_owned(),
            "Each font must be a group in curly brackets",
        ),
        (
            "[{ \"name\": \"A\" }]".to_owned(),
            "A font needs a \"name\" and a \"url\"",
        ),
        (
            "[{ \"name\": 5, \"url\": \"\" }]".to_owned(),
            "The name must be in quotes",
        ),
        (
            FONT.replace("name", "family").replace('{', "[{") + "]",
            "A font can't have a \"family\"",
        ),
    ] {
        let problems = parse_theme(&with_fonts(&imports, "Arial")).expect_err(&imports);
        assert_eq!(problems.len(), 1, "{imports} {problems:?}");
        assert_eq!(
            (problems[0].line, problems[0].message.as_str()),
            (3, message),
            "{imports}"
        );
    }
    for (extensions, message) in [
        (
            "{ \"microshopik\": {} }",
            "There is no extension called \"microshopik\"",
        ),
        (
            "{ \"microshopic\": { \"importFont\": [] } }",
            "There is no setting called \"importFont\"",
        ),
        ("[]", "$extensions must be a group in curly brackets"),
    ] {
        let problems =
            parse_theme(&format!("{{ \"$extensions\": {extensions} }}")).expect_err(message);
        assert_eq!(problems.len(), 1);
        assert_eq!(problems[0].message, message);
    }
}

#[test]
fn the_example_in_the_guide_works_and_shows_every_setting() {
    let guide = include_str!("../../../docs/themes.md");
    let (_, example) = guide.split_once("```json\n").unwrap();
    let (example, _) = example.split_once("```").unwrap();
    assert_eq!(theme(example).warnings, []);
    let default = theme("{}").css;
    for line in default.lines() {
        let Some((name, _)) = line
            .trim()
            .strip_prefix("--")
            .and_then(|l| l.split_once(':'))
        else {
            continue;
        };
        let name = name.replacen('-', ".", 1);
        assert!(guide.contains(&format!("| `{name}` |")), "{name}");
        let (_, key) = name.split_once('.').unwrap();
        assert!(example.contains(&format!("\"{key}\": {{")), "{name}");
    }
}

#[test]
fn references_can_not_get_around_a_limit() {
    let source = |size: &str| {
        format!(
            "{{ \"space\": {{ \"base\": {{\n\"$value\": \"{{radius.control}}\" }} }},\n\
             \"radius\": {{ \"control\": {{ \"$value\": {size} }} }} }}"
        )
    };
    assert_problems(
        &source("{ \"value\": 999, \"unit\": \"px\" }"),
        &[(
            2,
            "space.base must be from 0 to 48 px",
            "Give it a value of its own, or refer to a smaller one",
        )],
    );
    let theme = theme(&source("{ \"value\": 2, \"unit\": \"rem\" }"));
    assert!(theme.css.contains("--space-base: 2rem;"));
}
