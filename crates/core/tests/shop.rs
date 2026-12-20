use microshopic_core::{Country, Currency, Tax, parse_shop};

const SHIPPING: &str = "[shipping]\nUS = \"5\"\n";

#[test]
fn reads_a_shop() {
    for source in [
        "name = \"Mug shop\"\ncurrency = \"JPY\"\n",
        "\u{feff}# My shop\r\n\r\ncurrency = \"jpy\" # yen\r\nname = 'Mug shop'",
    ] {
        let shop = parse_shop(&format!("{source}\n{SHIPPING}")).unwrap();
        assert_eq!(shop.name, "Mug shop");
        assert_eq!(shop.currency.code(), "JPY");
    }
}

#[test]
fn reports_every_problem_and_keeps_a_valid_currency() {
    let invalid = parse_shop(&format!(
        "name = Mug shop\ncurrency = \"EUR\"\nslogan = \"x\"\n{SHIPPING}"
    ))
    .unwrap_err();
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
                "There is no setting called \"slogan\"",
                "Remove this line. The settings are: name, currency, tax, theme, show-shop-name, homepage"
            ),
        ]
    );
}

#[test]
fn the_right_currency_wins_over_a_misspelled_setting() {
    let source = "name = \"Shop\"\ncurency = \"EUR\"\ncurrency = \"JPY\"\n";
    let invalid = parse_shop(&format!("{source}{SHIPPING}")).unwrap_err();
    assert_eq!(invalid.currency, Currency::from_code("JPY"));
    assert_eq!(invalid.problems.len(), 1);
}

#[test]
fn a_broken_currency_does_not_fall_back_to_a_misspelled_setting() {
    for broken in ["\"BAD\"", "USD", "5", ""] {
        let source = format!("name = \"Shop\"\ncurency = \"JPY\"\ncurrency = {broken}\n");
        let invalid = parse_shop(&format!("{source}{SHIPPING}")).unwrap_err();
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
        let invalid = parse_shop(&format!("name = \"Shop\"\n{line}\n{SHIPPING}")).unwrap_err();
        assert_eq!(invalid.currency, None, "{line}");
        assert_eq!(invalid.problems.len(), 1, "{line}");
        assert_eq!(invalid.problems[0].line, 2, "{line}");
        assert_eq!(invalid.problems[0].help, help, "{line}");
    }
}

#[test]
fn reads_tax() {
    for (line, tax) in [
        ("", Tax::Included),
        ("tax = \"included\"", Tax::Included),
        ("tax = \"added\" # sales tax", Tax::Added),
    ] {
        let shop = parse_shop(&shop("USD", &format!("{line}\n{SHIPPING}"))).unwrap();
        assert_eq!(shop.tax, tax, "{line}");
    }
}

#[test]
fn explains_broken_tax() {
    let options = "Use \"included\" if your prices already have tax in them, or \"added\" if \
                   Stripe should add it at checkout";
    let wrong = "The tax must be \"included\" or \"added\"";
    for (line, message, help) in [
        (
            "tax = added",
            "The tax must be in quotes",
            "Write it like this: tax = \"added\"",
        ),
        (
            "tax = \"Included\"",
            wrong,
            "Write it like this: tax = \"included\"",
        ),
        (
            "tax = \"exclusive\"",
            wrong,
            "Write it like this: tax = \"added\"",
        ),
        ("tax = \"20%\"", wrong, options),
        ("tax = true", "The tax must be in quotes", options),
        ("tax =", "The tax has no value", options),
        (
            "taxes = \"added\"",
            "There is no setting called \"taxes\"",
            "Remove this line. The settings are: name, currency, tax, theme, show-shop-name, homepage",
        ),
        (
            "taxs = \"added\"",
            "There is no setting called \"taxs\"",
            "Did you mean \"tax\"?",
        ),
        (
            "VAT = \"20\"",
            "There is no setting called \"VAT\"",
            "Use \"tax\" to say if your prices have tax in them, for example tax = \"included\"",
        ),
    ] {
        let problems = parse_shop(&shop("USD", &format!("{line}\n{SHIPPING}")));
        let problems = problems.unwrap_err().problems;
        assert_eq!(problems.len(), 1, "{line}: {problems:?}");
        assert_eq!(problems[0].line, 3, "{line}");
        assert_eq!(problems[0].message, message, "{line}");
        assert_eq!(problems[0].help, help, "{line}");
    }

    let below_shipping = shop("USD", &format!("{SHIPPING}tax = \"added\""));
    let problems = parse_shop(&below_shipping).unwrap_err().problems;
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(
        problems[0].help,
        "Move it above the line that says [shipping]"
    );
}

#[test]
fn an_empty_file_misses_every_setting() {
    let problems = parse_shop("").unwrap_err().problems;
    let messages: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "The name is missing",
            "The currency is missing",
            "The shipping prices are missing"
        ]
    );
}

fn shop(currency: &str, rest: &str) -> String {
    format!("name = \"Shop\"\ncurrency = \"{currency}\"\n{rest}\n")
}

#[test]
fn reads_shipping_prices() {
    let price = |source: &str, code: &str| {
        let shop = parse_shop(source).unwrap();
        shop.shipping.price(Country::from_code(code).unwrap())
    };
    let everywhere = shop(
        "USD",
        "\n[shipping] # per order\nUS = \"5.00\"\n\n# Free\nNO = \"0.00\"\nOTHER = \"15\"",
    );
    assert_eq!(price(&everywhere, "US"), Some(500));
    assert_eq!(price(&everywhere, "NO"), Some(0));
    assert_eq!(price(&everywhere, "JP"), Some(1500));

    let one_country = shop("ISK", "[shipping]\nIS = \"900\"");
    assert_eq!(price(&one_country, "IS"), Some(90_000));
    assert_eq!(price(&one_country, "US"), None);
}

#[test]
fn explains_broken_shipping() {
    let codes = "Use a two-letter code such as US, or OTHER for all other countries";
    let quotes = "The price for US must be in quotes";
    for (line, message, help) in [
        ("US = 5.00", quotes, "Write it like this: US = \"5.00\""),
        ("US = free", quotes, "Write it like this: US = \"0\""),
        (
            "US = \"$5\"",
            "plain number",
            "Write it like this: US = \"5\"",
        ),
        (
            "CA = \"cheap\"",
            "plain number",
            "For example: CA = \"5.00\"",
        ),
        (
            "US / 5.00",
            "must be an = sign after \"US\"",
            "For example: US = \"5.00\"",
        ),
        (
            "US: \"5.00\"",
            "must be an = sign",
            "Write it like this: US = \"5.00\"",
        ),
        (
            "UK = \"5.00\"",
            "no country code \"UK\"",
            "Did you mean \"GB\"?",
        ),
        (
            "us = \"5.00\"",
            "no country code \"us\"",
            "Did you mean \"US\"?",
        ),
        (
            "Canada = \"5.00\"",
            "no country code \"Canada\"",
            "Did you mean \"CA\"?",
        ),
        (
            "Other = \"5.00\"",
            "no country code",
            "Did you mean \"OTHER\"?",
        ),
        ("XX = \"5.00\"", "no country code \"XX\"", codes),
        (
            "EU = \"5.00\"",
            "no country code",
            "Add a line for each country, such as DE or FR",
        ),
        ("5.00", "not a setting", "Write a country code and a price"),
        (
            "JP = \"1\"\nJP = \"2\"",
            "The price for JP is already set on line 4",
            "Remove one",
        ),
        (
            "US = \"1\"\n[shipping]",
            "already a [shipping] line on line 3",
            "Remove this line",
        ),
        (
            "US = \"1\"\n[theme]",
            "no section called [theme]",
            "The only section is [shipping]",
        ),
        ("US = \"1\"\nname = \"Two\"", "already set", "Remove one"),
        (
            "",
            "no shipping prices below this line",
            "like this: OTHER = \"5.00\"",
        ),
    ] {
        let problems = parse_shop(&shop("USD", &format!("[shipping]\n{line}")));
        let problems = problems.unwrap_err().problems;
        let found = problems
            .iter()
            .find(|p| p.message.contains(message) && p.help.contains(help));
        assert!(found.is_some(), "{line}: {problems:?}");
        let expected = if line.contains("name") { 2 } else { 1 };
        assert_eq!(problems.len(), expected, "{line}: {problems:?}");
    }
}

#[test]
fn explains_misplaced_lines() {
    for (source, line, message, help) in [
        (
            "name = \"Shop\"\n[shipping]\nUS = \"500\"\ncurrency = \"JPY\"",
            4,
            "wrong place",
            "Move it above the line that says [shipping]",
        ),
        (
            "name = \"Shop\"\ncurrency = \"USD\"\n[shiping]\nUS = \"5.00\"",
            3,
            "no section called [shiping]",
            "Did you mean [shipping]?",
        ),
    ] {
        let problems = parse_shop(source).unwrap_err().problems;
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].line, line);
        assert!(problems[0].message.contains(message), "{problems:?}");
        assert_eq!(problems[0].help, help);
    }

    for header in ["[shipping", "[[shipping]]", "[shipping]]", "[shipping] US"] {
        let source = shop("USD", &format!("{header}\nUS = \"5.00\""));
        let problems = parse_shop(&source).unwrap_err().problems;
        assert_eq!(problems.len(), 1, "{header}: {problems:?}");
        assert_eq!(problems[0].line, 3, "{header}");
        assert_eq!(problems[0].help, "Replace it with [shipping]", "{header}");
    }
    assert!(parse_shop(&shop("USD", "[ shipping ] # per order\nUS = \"5.00\"")).is_ok());

    let no_header = shop("USD", "US = \"5.00\"");
    let problems = parse_shop(&no_header).unwrap_err().problems;
    assert_eq!(problems.len(), 2);
    assert_eq!(problems[1].line, 3);
    assert_eq!(
        problems[1].help,
        "Move it below a line that says [shipping]"
    );
}

#[test]
fn reads_the_theme_even_if_something_else_is_broken() {
    let theme = |source: &str| parse_shop(&format!("{source}{SHIPPING}"));
    let shop = theme("name = \"Shop\"\ncurrency = \"USD\"\n").unwrap();
    assert_eq!(shop.theme, None);
    let shop = theme("name = \"Shop\"\ntheme = \"paper-2\"\ncurrency = \"USD\"\n").unwrap();
    let setting = shop.theme.unwrap();
    assert_eq!((setting.name.as_str(), setting.line), ("paper-2", 2));
    let shop = theme("name = \"Shop\"\ntheme = \"_custom\"\ncurrency = \"USD\"\n").unwrap();
    assert_eq!(shop.theme.unwrap().name, "_custom");
    let invalid = theme("name = Shop\ntheme = \"paper\"\n").unwrap_err();
    assert_eq!(invalid.theme.unwrap().name, "paper");
}

#[test]
fn explains_broken_themes() {
    for (value, help) in [
        ("paper", "Write it like this: theme = \"paper\""),
        ("\"Paper\"", "Write it like this: theme = \"paper\""),
        ("\"My theme\"", "Write it like this: theme = \"my-theme\""),
        (
            "\"themes/paper.tokens.json\"",
            "Write it like this: theme = \"paper\"",
        ),
        ("\"../paper.json\"", "Write it like this: theme = \"paper\""),
        ("\"päper\"", "For example: theme = \"paper\""),
        (
            "\"_Custom.tokens.json\"",
            "Write it like this: theme = \"_custom\"",
        ),
        ("\"_\"", "For example: theme = \"paper\""),
        ("\"..\"", "For example: theme = \"paper\""),
        ("5", "Write it like this: theme = \"5\""),
    ] {
        let source = format!("name = \"Shop\"\ncurrency = \"USD\"\ntheme = {value}\n{SHIPPING}");
        let invalid = parse_shop(&source).unwrap_err();
        assert_eq!(invalid.problems.len(), 1, "{value}");
        let problem = &invalid.problems[0];
        assert_eq!((problem.line, problem.help.as_str()), (3, help), "{value}");
        assert_eq!(invalid.theme, None);
    }
}

#[test]
fn the_name_can_be_hidden() {
    let source = |line: &str| format!("name = \"Shop\"\ncurrency = \"USD\"\n{line}\n{SHIPPING}");
    for (line, hidden_at) in [
        ("", None),
        ("show-shop-name = true", None),
        ("show-shop-name = false # only the logo", Some(3)),
    ] {
        let shop = parse_shop(&source(line)).unwrap();
        assert_eq!(shop.name_hidden_at, hidden_at, "{line}");
    }

    let kind = "The show-shop-name setting must be true or false without quotes";
    let is_false = "Write it like this: show-shop-name = false";
    for (line, message, help) in [
        ("show-shop-name = \"false\"", kind, is_false),
        ("show-shop-name = no", kind, is_false),
        ("show-shop-name = False", kind, is_false),
        (
            "show-shop-name = \"yes\"",
            kind,
            "Write it like this: show-shop-name = true",
        ),
        (
            "show-shop-name = maybe",
            kind,
            "Use true to show the name next to the logo, or false to show only the logo",
        ),
        (
            "show-shop-name: false",
            "There must be an = sign after \"show-shop-name\"",
            is_false,
        ),
        (
            "show_shop_name = false",
            "There is no setting called \"show_shop_name\"",
            "Did you mean \"show-shop-name\"?",
        ),
        (
            "show-name = false",
            "There is no setting called \"show-name\"",
            "To show only the logo, write show-shop-name = false",
        ),
        (
            "logo = \"logo.png\"",
            "There is no setting called \"logo\"",
            "Remove this line. Upload the logo as logo.png, next to shop.toml, and it's shown by itself",
        ),
    ] {
        let problems = parse_shop(&source(line)).unwrap_err().problems;
        let found: Vec<(usize, &str, &str)> = problems
            .iter()
            .map(|p| (p.line, p.message.as_str(), p.help.as_str()))
            .collect();
        assert_eq!(found, [(3, message, help)], "{line}");
    }
}

#[test]
fn reads_the_homepage() {
    let source = |line: &str| format!("name = \"Shop\"\ncurrency = \"USD\"\n{line}\n{SHIPPING}");
    assert_eq!(parse_shop(&source("")).unwrap().homepage, None);
    for address in [
        "https://example.com",
        "http://www.example.com/",
        "https://social.example/@me?tab=shop",
        "https://müller.example",
        "https://example.com:8443/me",
    ] {
        let shop = parse_shop(&source(&format!("homepage = \"{address}\""))).unwrap();
        assert_eq!(shop.homepage.as_deref(), Some(address));
    }

    let full = "The homepage must be a full address, starting with https://";
    let fixed = "Write it like this: homepage = \"https://example.com/me\"";
    let example = "For example: homepage = \"https://example.com\"";
    for (line, message, help) in [
        ("homepage = \"example.com/me\"", full, fixed),
        (
            "homepage = example.com/me",
            "The homepage must be in quotes",
            fixed,
        ),
        ("homepage = \"javascript:alert(1)\"", full, example),
        ("homepage = \"javascript://example.com\"", full, example),
        ("homepage = \"me@example.com\"", full, example),
        ("homepage = \"https://\"", full, example),
        ("homepage = \"https://example.com:\"", full, example),
        ("homepage = \"https://example.com:99999\"", full, example),
        ("homepage = \"https://my site.com\"", full, example),
        ("homepage = \"my site\"", full, example),
        (
            "website = \"https://example.com\"",
            "There is no setting called \"website\"",
            "Use \"homepage\" for your own website, for example homepage = \"https://example.com\"",
        ),
    ] {
        let problems = parse_shop(&source(line)).unwrap_err().problems;
        let found: Vec<(usize, &str, &str)> = problems
            .iter()
            .map(|p| (p.line, p.message.as_str(), p.help.as_str()))
            .collect();
        assert_eq!(found, [(3, message, help)], "{line}");
    }
}
