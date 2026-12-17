use microshopic_core::{Currency, parse_shop};

#[test]
fn reads_a_shop() {
    for source in [
        "name = \"Mug shop\"\ncurrency = \"JPY\"\n",
        "\u{feff}# My shop\r\n\r\ncurrency = \"jpy\" # yen\r\nname = 'Mug shop'",
    ] {
        let shop = parse_shop(source).unwrap();
        assert_eq!(shop.name, "Mug shop");
        assert_eq!(shop.currency.code(), "JPY");
    }
}

#[test]
fn reports_every_problem_and_keeps_a_valid_currency() {
    let invalid = parse_shop("name = Mug shop\ncurrency = \"EUR\"\ntheme = \"x\"\n").unwrap_err();
    assert_eq!(invalid.currency, Currency::from_code("EUR"));
    let found: Vec<(usize, &str, &str)> = invalid
        .problems
        .iter()
        .map(|p| (p.line, p.message.as_str(), p.help.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (
                1,
                "The name must be in quotes",
                "Write it like this: name = \"Mug shop\""
            ),
            (
                3,
                "There is no setting called \"theme\"",
                "Remove this line: themes are not supported yet"
            ),
        ]
    );
}

#[test]
fn the_right_currency_wins_over_a_misspelled_setting() {
    let source = "name = \"Shop\"\ncurency = \"EUR\"\ncurrency = \"JPY\"\n";
    let invalid = parse_shop(source).unwrap_err();
    assert_eq!(invalid.currency, Currency::from_code("JPY"));
    assert_eq!(invalid.problems.len(), 1);
}

#[test]
fn a_broken_currency_does_not_fall_back_to_a_misspelled_setting() {
    for broken in ["\"BAD\"", "USD", "5", ""] {
        let source = format!("name = \"Shop\"\ncurency = \"JPY\"\ncurrency = {broken}\n");
        let invalid = parse_shop(&source).unwrap_err();
        assert_eq!(invalid.currency, None, "{broken}");
        assert_eq!(invalid.problems.len(), 2, "{broken}");
    }
}

#[test]
fn explains_broken_currencies() {
    let codes = "Use a three-letter code in quotes, such as \"USD\", \"EUR\" or \"JPY\"";
    for (line, help) in [
        ("currency = eur", "Write it like this: currency = \"EUR\""),
        ("currency = \"€\"", "Write it like this: currency = \"EUR\""),
        ("currency = $", codes),
        ("currency = \"BTC\"", codes),
        ("currency =", codes),
    ] {
        let invalid = parse_shop(&format!("name = \"Shop\"\n{line}\n")).unwrap_err();
        assert_eq!(invalid.currency, None, "{line}");
        assert_eq!(invalid.problems.len(), 1, "{line}");
        assert_eq!(invalid.problems[0].line, 2, "{line}");
        assert_eq!(invalid.problems[0].help, help, "{line}");
    }
}

#[test]
fn an_empty_file_misses_both_settings() {
    let problems = parse_shop("").unwrap_err().problems;
    let messages: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    assert_eq!(messages, ["The name is missing", "The currency is missing"]);
}
