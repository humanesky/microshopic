/// Converts a price such as `24.00` to the currency's smallest unit, without floats.
///
/// `decimals` is how many decimals the currency has: 2 for USD, 0 for JPY.
pub(crate) fn parse(text: &str, decimals: usize) -> Result<u64, String> {
    match parse_or_free(text, decimals) {
        Ok(0) => Err("The price must be more than zero".into()),
        result => result,
    }
}

/// Like [`parse`], but the price can be zero.
pub(crate) fn parse_or_free(text: &str, decimals: usize) -> Result<u64, String> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let is_number = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let has_right_decimals = if text.contains('.') {
        decimals > 0 && fraction.len() == decimals
    } else {
        true
    };

    if whole.is_empty() || !is_number(whole) || !is_number(fraction) || !has_right_decimals {
        return Err(if decimals == 0 {
            "The price must be a whole number, because this currency has no decimals".into()
        } else {
            format!("The price must be a plain number with {decimals} decimals after a dot")
        });
    }

    let digits = format!("{whole}{fraction:0<decimals$}");
    digits.parse().map_err(|_| "The price is too large".into())
}

/// Rewrites a price such as `$24` or `1.200,00` in the accepted form.
///
/// Returns `None` unless the meaning is clear: `1,200` could be 1200 or 1.2.
pub(crate) fn suggest(text: &str, decimals: usize) -> Option<String> {
    let number = strip_currency(text)?;
    if parse(number, decimals).is_ok() {
        return Some(number.to_owned());
    }

    let separator = number.rfind(['.', ','])?;
    let (whole, rest) = number.split_at_checked(separator)?;
    let mut rest = rest.chars();
    let separator = rest.next()?;
    let fraction = rest.as_str();

    // One separator before three digits may mark thousands, even if the currency has 3 decimals.
    if fraction.len() == 3 && whole.len() <= 3 {
        return None;
    }
    let whole = join_thousands(whole, separator)?;
    let fixed = match fraction.len() {
        len if decimals > 0 && len == decimals => format!("{whole}.{fraction}"),
        1 if decimals == 2 => format!("{whole}.{fraction}0"),
        1 | 2 if decimals == 0 && fraction.bytes().all(|b| b == b'0') => whole,
        _ => return None,
    };
    parse(&fixed, decimals).ok().map(|_| fixed)
}

/// Removes a currency sign or code around a number.
///
/// Returns `None` for any other text, because it can change the meaning: `.50`, `50¢`, `24k`.
fn strip_currency(text: &str) -> Option<&str> {
    let is_currency = |mark: &str| {
        matches!(
            mark.trim(),
            "" | "$" | "US$" | "€" | "£" | "¥" | "₩" | "₹" | "zł" | "kr"
        ) || (mark.trim().len() == 3 && mark.trim().bytes().all(|b| b.is_ascii_uppercase()))
    };
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let end = text.rfind(|c: char| c.is_ascii_digit())? + 1;
    (is_currency(text.get(..start)?) && is_currency(text.get(end..)?))
        .then(|| text.get(start..end))
        .flatten()
}

/// Removes thousands separators, if that's what the separators are. They can't be the same
/// character as the decimal separator.
fn join_thousands(whole: &str, decimal_separator: char) -> Option<String> {
    let mut groups = whole.split(['.', ',']);
    let first = groups.next()?;
    let rest: Vec<&str> = groups.collect();
    let is_grouped = rest.is_empty()
        || (first.len() <= 3
            && rest.iter().all(|group| group.len() == 3)
            && !whole.contains(decimal_separator));
    is_grouped.then(|| format!("{first}{}", rest.concat()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_the_smallest_unit() {
        for (text, decimals, expected) in [
            ("24.00", 2, 2400),
            ("24", 2, 2400),
            ("0.50", 2, 50),
            ("19.99", 2, 1999),
            ("2400", 0, 2400),
            ("1.234", 3, 1234),
        ] {
            assert_eq!(parse(text, decimals), Ok(expected), "{text}");
        }
    }

    #[test]
    fn rejects_everything_else() {
        for (text, decimals) in [
            ("", 2),
            (".", 2),
            (".50", 2),
            ("24.", 2),
            ("24.5", 2),
            ("24.000", 2),
            ("24,00", 2),
            ("$24", 2),
            ("-24.00", 2),
            ("1 200", 2),
            ("1.2.3", 2),
            ("٢٤", 2),
            ("0.00", 2),
            ("24.00", 0),
            ("24.", 0),
            ("99999999999999999999", 2),
        ] {
            assert!(parse(text, decimals).is_err(), "{text}");
        }
    }

    #[test]
    fn suggests_only_when_the_meaning_is_clear() {
        for (text, decimals, expected) in [
            ("24,00", 2, Some("24.00")),
            ("$24", 2, Some("24")),
            ("24.00 USD", 2, Some("24.00")),
            ("€ 24,50", 2, Some("24.50")),
            ("24.5", 2, Some("24.50")),
            ("1,200.00", 2, Some("1200.00")),
            ("1.200,00", 2, Some("1200.00")),
            ("1,234,567.00", 2, Some("1234567.00")),
            ("2400.00", 0, Some("2400")),
            ("1,200", 2, None),
            ("1,200", 0, None),
            ("24.50", 0, None),
            ("1,2,3.00", 2, None),
            ("-24.00", 2, None),
            ("0.00", 2, None),
            ("free", 2, None),
            // Text around the number can change its meaning.
            (".50", 2, None),
            ("$.99", 2, None),
            (",50", 2, None),
            ("50¢", 2, None),
            ("50c", 2, None),
            ("24k", 2, None),
            ("24.", 2, None),
            ("2 for 24.00", 2, None),
            // Three digits after a separator may be thousands or decimals.
            ("1,234", 3, None),
            ("1.234.567", 3, None),
            ("1.234", 3, Some("1.234")),
            ("1,234.567", 3, Some("1234.567")),
            ("1234,567", 3, Some("1234.567")),
        ] {
            assert_eq!(suggest(text, decimals).as_deref(), expected, "{text}");
        }
    }
}
