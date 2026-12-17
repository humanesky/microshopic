#![allow(clippy::expect_used)] // Clippy only exempts #[test] functions, not their helpers.

use microshopic_core::{Currency, Problem, Product, Status, parse_product};

const VALID: &str = r#"+++
name = "Blue mug"
price = "24.00"
status = "sold"
order = 10
+++

Hand-thrown stoneware, 350 ml.

![Size chart](size-chart.jpg)
"#;

fn parse(source: &str) -> Result<Product, Vec<Problem>> {
    parse_product(source, Currency::USD, &["size-chart.jpg".into()])
}

/// Checks the line, message and help of every reported problem.
#[track_caller]
fn assert_problems(source: &str, expected: &[(usize, &str, &str)]) {
    let problems = parse(source).expect_err(source);
    let found: Vec<(usize, &str, &str)> = problems
        .iter()
        .map(|p| (p.line, p.message.as_str(), p.help.as_str()))
        .collect();
    assert_eq!(found, expected, "\n{source}");
}

/// Checks one broken setting, in a file that is otherwise fine.
#[track_caller]
fn assert_setting(setting: &str, message: &str, help: &str) {
    let (name, price) = match setting {
        s if s.to_lowercase().starts_with("name") => ("", "price = \"24.00\""),
        s if s.to_lowercase().starts_with("price") => ("name = \"Blue mug\"", ""),
        _ => ("name = \"Blue mug\"", "price = \"24.00\""),
    };
    let file = |setting: &str| format!("+++\n{name}\n{price}\n{setting}\n+++\nText\n");
    assert_problems(&file(setting), &[(4, message, help)]);

    // Doing exactly what the message says must work.
    if let Some(fixed) = help.strip_prefix("Write it like this: ") {
        assert!(parse(&file(fixed)).is_ok(), "suggested fix fails: {fixed}");
    }
}

#[test]
fn reads_a_product() {
    assert_eq!(
        parse(VALID),
        Ok(Product {
            name: "Blue mug".into(),
            price: 2400,
            status: Status::Sold,
            order: Some(10),
            description: "Hand-thrown stoneware, 350 ml.\n\n![Size chart](size-chart.jpg)".into(),
            description_line: 8,
        })
    );
}

#[test]
fn status_order_and_description_are_optional() {
    let product = parse("+++\nname = \"Mug\"\nprice = \"5\"\n+++").unwrap();
    assert_eq!(product.status, Status::Available);
    assert_eq!(product.order, None);
    assert_eq!(product.description, "");
}

#[test]
fn accepts_harmless_differences() {
    let expected = parse(VALID);
    assert_eq!(parse(&VALID.replace('\n', "\r\n")), expected);
    assert_eq!(parse(&format!("\u{feff}{VALID}")), expected);
    assert_eq!(parse(&VALID.replace("+++\n", "+++  \n")), expected);

    for name in [
        "name = 'Blue mug'",
        "  name=\"Blue mug\"",
        "name = \"Blue mug\" # bestseller",
    ] {
        assert_eq!(parse(&VALID.replace("name = \"Blue mug\"", name)), expected);
    }
}

#[test]
fn keeps_special_characters_in_names() {
    let source = VALID.replace("Blue mug", "Mum’s café mug: 100% #1 = 青い");
    assert_eq!(
        parse(&source).unwrap().name,
        "Mum’s café mug: 100% #1 = 青い"
    );
}

#[test]
fn plus_signs_in_the_description_are_text() {
    let source = format!("{VALID}\n+++\nMore text\n");
    assert!(
        parse(&source)
            .unwrap()
            .description
            .ends_with("+++\nMore text")
    );
}

#[test]
fn price_follows_the_currency() {
    let parse_in = |source: &str, code| {
        let currency = Currency::from_code(code).unwrap();
        parse_product(source, currency, &["size-chart.jpg".into()])
    };
    let whole = VALID.replace("24.00", "2400");
    assert_eq!(parse_in(&whole, "JPY").unwrap().price, 2400);
    assert_eq!(parse_in(&whole, "EUR").unwrap().price, 240_000);
    // No decimals, but Stripe counts these in hundredths.
    assert_eq!(parse_in(&whole, "ISK").unwrap().price, 240_000);
    assert_eq!(parse_in(&whole, "UGX").unwrap().price, 240_000);

    // Fits before the multiplication, but not after it. Repeating it wouldn't help.
    let huge = VALID.replace("24.00", "1000000000000000000");
    let problems = parse_in(&huge, "ISK").unwrap_err();
    assert_eq!(problems[0].message, "The price is too large");
    assert_eq!(problems[0].help, "For example: price = \"2400\"");

    let problems = parse_in(VALID, "JPY").unwrap_err();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, 3);
    assert!(problems[0].message.contains("no decimals"));
    assert_eq!(problems[0].help, "Write it like this: price = \"24\"");
}

#[test]
fn reports_settings_and_description_together() {
    assert_problems(
        "+++\nname = \"Mug\"\nprice = 5\n+++\n\nA <b>mug</b>\n",
        &[
            (
                3,
                "The price must be in quotes",
                "Write it like this: price = \"5\"",
            ),
            (
                6,
                "HTML is not allowed in the description",
                "Use Markdown instead, for example **bold** or [link](https://example.com)",
            ),
        ],
    );
}

#[test]
fn explains_broken_prices() {
    let quotes = "The price must be in quotes";
    let number = "The price must be a plain number with 2 decimals after a dot";
    let fixed = "Write it like this: price = \"24.00\"";
    let example = "For example: price = \"24.00\"";

    assert_setting("price = 24.00", quotes, fixed);
    assert_setting("price = 24,00", quotes, fixed);
    assert_setting("price = 24.00 # sale", quotes, fixed);
    assert_setting("price = $24", quotes, "Write it like this: price = \"24\"");
    assert_setting("price = \"24,00\"", number, fixed);
    assert_setting("price = \"$24.00\"", number, fixed);
    assert_setting("price = \"1,200\"", number, example);
    assert_setting("price = .50", quotes, example);
    assert_setting("price = \"free\"", number, example);
    assert_setting("price = \"\"", "The price is empty", example);
    assert_setting("price = \"0\"", "The price must be more than zero", example);
    assert_setting("price =", "The price has no value", example);
}

#[test]
fn explains_broken_quotes() {
    let fixed = "Write it like this: name = \"Blue mug\"";
    let curly = "The quotes must be straight (\"), not curly or angled";

    assert_setting("name = Blue mug", "The name must be in quotes", fixed);
    assert_setting("name = “Blue mug”", curly, fixed);
    assert_setting("name = „Blue mug”", curly, fixed);
    assert_setting("name = \"Blue mug”", curly, fixed);
    assert_setting("name = \"Blue mug", "A quote mark is missing", fixed);
    assert_setting("name = Blue mug\"", "A quote mark is missing", fixed);
    assert_setting(
        "name = \"",
        "A quote mark is missing",
        "For example: name = \"Blue mug\"",
    );
    assert_setting(
        "name = \" \"",
        "The name is empty",
        "For example: name = \"Blue mug\"",
    );
    assert_setting(
        "name = \"5\" mug\"",
        "This line can't be read",
        "Write it like this: name = '5\" mug'",
    );
}

#[test]
fn explains_a_missing_equals_sign() {
    let message = "There must be an = sign after \"price\"";
    let fixed = "Write it like this: price = \"24.00\"";
    assert_setting("price: 24.00", message, fixed);
    assert_setting("price \"24.00\"", message, fixed);
}

#[test]
fn explains_broken_status_and_order() {
    let status = "Write it like this: status = \"sold\"";
    let order = "The order must be a whole number without quotes";
    assert_setting("status = \"Sold\"", "\"Sold\" is not a status", status);
    assert_setting("status = sold", "The status must be in quotes", status);
    assert_setting(
        "status = \"gone\"",
        "\"gone\" is not a status",
        "Use one of: available, sold, hidden",
    );
    assert_setting(
        "status = \"unavailable\"",
        "\"unavailable\" is not a status",
        "Use one of: available, sold, hidden",
    );
    assert_setting("order = \"10\"", order, "Write it like this: order = 10");
    assert_setting("order = first", order, "For example: order = 10");
}

#[test]
fn explains_unknown_settings() {
    assert_setting(
        "colour = \"blue\"",
        "There is no setting called \"colour\"",
        "Remove this line. The settings are: name, price, status, order",
    );
    assert_setting(
        "images = [\"front.jpg\"]",
        "There is no setting called \"images\"",
        "Remove this line: the gallery shows every image in the product's folder",
    );
    assert_setting(
        "[product]",
        "Sections in [brackets] are not used here",
        "Remove this line",
    );
    assert_setting(
        "A lovely mug",
        "This line is not a setting",
        "Remove it, or move it below the second +++ line if it belongs to the description",
    );
}

#[test]
fn misspelled_settings_are_not_also_reported_as_missing() {
    assert_problems(
        "+++\nnmae = \"Blue mug\"\nPrice = 24\n+++\n",
        &[
            (
                2,
                "There is no setting called \"nmae\"",
                "Did you mean \"name\"?",
            ),
            (
                3,
                "There is no setting called \"Price\"",
                "Did you mean \"price\"?",
            ),
            (
                3,
                "The price must be in quotes",
                "Write it like this: price = \"24\"",
            ),
        ],
    );
}

#[test]
fn a_misspelled_setting_never_replaces_the_right_one() {
    let typo = (
        2,
        "There is no setting called \"nmae\"",
        "Did you mean \"name\"?",
    );
    assert_problems(
        "+++\nnmae = \"A\"\nname = \"B\"\nprice = \"5\"\n+++\n",
        &[typo],
    );
    assert_problems(
        "+++\nname = \"B\"\nnmae = 5\nprice = \"5\"\n+++\n",
        &[(3, typo.1, typo.2)],
    );
}

#[test]
fn reports_duplicates_and_missing_settings() {
    assert_problems(
        "+++\nname = \"A\"\nname = \"B\"\n+++\n",
        &[
            (
                1,
                "The price is missing",
                "Add a line like this: price = \"24.00\"",
            ),
            (
                3,
                "The name is already set on line 2",
                "Remove one of the two lines",
            ),
        ],
    );
}

#[test]
fn reports_every_problem_at_once() {
    assert_problems(
        "+++\nname = “Blue mug”\nprice = 24,00\nstatus = \"slod\"\nsize = \"L\"\n+++\n",
        &[
            (
                2,
                "The quotes must be straight (\"), not curly or angled",
                "Write it like this: name = \"Blue mug\"",
            ),
            (
                3,
                "The price must be in quotes",
                "Write it like this: price = \"24.00\"",
            ),
            (
                4,
                "\"slod\" is not a status",
                "Write it like this: status = \"sold\"",
            ),
            (
                5,
                "There is no setting called \"size\"",
                "Remove this line. The settings are: name, price, status, order",
            ),
        ],
    );
}

#[test]
fn explains_broken_fences() {
    let settings = "name = \"Mug\"\nprice = \"5.00\"\n";
    let missing_end = "The +++ line after the settings is missing";
    let add_below = "Add a line with only +++ below this one";

    assert_problems(
        &format!("{settings}+++\nText\n"),
        &[(
            1,
            "The +++ line before the settings is missing",
            "Add a line with only +++ above this one",
        )],
    );
    assert_problems(
        &format!("+++\n{settings}\n# Heading\n\nText\n"),
        &[(3, missing_end, add_below)],
    );
    assert_problems(&format!("+++\n{settings}"), &[(3, missing_end, add_below)]);
    assert_problems(
        &format!("---\n{settings}---\nText\n"),
        &[
            (
                1,
                "The settings must start with a +++ line",
                "Replace this line with +++",
            ),
            (
                4,
                "The settings must end with a +++ line",
                "Replace this line with +++",
            ),
        ],
    );
    assert_problems(
        &format!("+++\n{settings}++\nText\n"),
        &[(
            4,
            "The settings must end with a +++ line",
            "Replace this line with +++",
        )],
    );
}

#[test]
fn settings_are_still_checked_when_a_fence_is_missing() {
    assert_problems(
        "+++\nname = \"Mug\"\nprice = 5\n\nText\n",
        &[
            (
                3,
                "The +++ line after the settings is missing",
                "Add a line with only +++ below this one",
            ),
            (
                3,
                "The price must be in quotes",
                "Write it like this: price = \"5\"",
            ),
        ],
    );
}

#[test]
fn explains_files_without_settings() {
    let empty = "Add the product's settings between two +++ lines";
    assert_problems("", &[(1, "The file is empty", empty)]);
    assert_problems("\n \n", &[(1, "The file is empty", empty)]);
    assert_problems(
        "A lovely mug.\n",
        &[(
            1,
            "The +++ line before the settings is missing",
            "Add a line with only +++ above this one",
        )],
    );
}

/// Cuts, deletes and inserts characters everywhere. Any result is fine, except a panic or a
/// problem that points outside the file.
#[test]
fn survives_damaged_files() {
    let chars: Vec<char> = VALID.chars().collect();
    let check = |damaged: String| {
        if let Err(problems) = parse(&damaged) {
            assert!(!problems.is_empty());
            let lines = damaged.lines().count().max(1);
            for problem in problems {
                assert!(
                    (1..=lines).contains(&problem.line),
                    "{problem:?}\n{damaged}"
                );
            }
        }
    };
    for index in 0..chars.len() {
        check(chars[..index].iter().collect());
        check(chars[index..].iter().collect());
        let (before, after) = chars.split_at(index);
        check(before.iter().chain(&after[1..]).collect());
        for inserted in [
            '"', '”', '+', '=', ':', '[', '#', '\\', '\n', '\u{a0}', '青',
        ] {
            check(before.iter().chain([&inserted]).chain(after).collect());
        }
    }
}
