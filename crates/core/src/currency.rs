/// Currencies that Stripe can charge cards in: <https://docs.stripe.com/currencies>.
const CODES: [&str; 134] = [
    "AED", "AFN", "ALL", "AMD", "ANG", "AOA", "ARS", "AUD", "AWG", "AZN", "BAM", "BBD", "BDT",
    "BIF", "BMD", "BND", "BOB", "BRL", "BSD", "BWP", "BYN", "BZD", "CAD", "CDF", "CHF", "CLP",
    "CNY", "COP", "CRC", "CVE", "CZK", "DJF", "DKK", "DOP", "DZD", "EGP", "ETB", "EUR", "FJD",
    "FKP", "GBP", "GEL", "GIP", "GMD", "GNF", "GTQ", "GYD", "HKD", "HNL", "HTG", "HUF", "IDR",
    "ILS", "INR", "ISK", "JMD", "JPY", "KES", "KGS", "KHR", "KMF", "KRW", "KYD", "KZT", "LAK",
    "LBP", "LKR", "LRD", "LSL", "MAD", "MDL", "MGA", "MKD", "MMK", "MNT", "MOP", "MUR", "MVR",
    "MWK", "MXN", "MYR", "MZN", "NAD", "NGN", "NIO", "NOK", "NPR", "NZD", "PAB", "PEN", "PGK",
    "PHP", "PKR", "PLN", "PYG", "QAR", "RON", "RSD", "RUB", "RWF", "SAR", "SBD", "SCR", "SEK",
    "SGD", "SHP", "SLE", "SOS", "SRD", "STD", "SZL", "THB", "TJS", "TOP", "TRY", "TTD", "TWD",
    "TZS", "UAH", "UGX", "USD", "UYU", "UZS", "VND", "VUV", "WST", "XAF", "XCD", "XCG", "XOF",
    "XPF", "YER", "ZAR", "ZMW",
];

/// Currencies without decimals.
const ZERO_DECIMAL: [&str; 17] = [
    "BIF", "CLP", "DJF", "GNF", "ISK", "JPY", "KMF", "KRW", "MGA", "PYG", "RWF", "UGX", "VND",
    "VUV", "XAF", "XOF", "XPF",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Currency {
    code: &'static str,
}

impl Currency {
    pub const USD: Self = Self { code: "USD" };

    /// Finds a currency by its three-letter code, in upper or lower case.
    pub fn from_code(code: &str) -> Option<Self> {
        CODES
            .iter()
            .find(|known| known.eq_ignore_ascii_case(code))
            .map(|code| Self { code })
    }

    /// The code in upper case. Stripe's API expects lower case.
    pub fn code(self) -> &'static str {
        self.code
    }

    /// How many decimals prices have.
    pub fn decimals(self) -> usize {
        if ZERO_DECIMAL.contains(&self.code) {
            0
        } else {
            2
        }
    }

    /// What an amount from a [`Product`](crate::Product) is divided by to get the price people see.
    pub fn divisor(self) -> u64 {
        if self.decimals() == 0 {
            self.stripe_factor()
        } else {
            100
        }
    }

    /// Writes an amount from a [`Product`](crate::Product) for people, such as `1,200.00 USD`.
    pub fn format(self, amount: u64) -> String {
        let amount = amount / self.stripe_factor();
        let (whole, fraction) = if self.decimals() == 0 {
            (amount, String::new())
        } else {
            (amount / 100, format!(".{:02}", amount % 100))
        };
        let digits = whole.to_string();
        let mut grouped = String::new();
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        format!("{grouped}{fraction} {}", self.code)
    }

    /// What a price without its decimal point is multiplied by to get Stripe's amount.
    ///
    /// ISK and UGX have no decimals, but Stripe still counts them in hundredths.
    pub(crate) fn stripe_factor(self) -> u64 {
        if matches!(self.code, "ISK" | "UGX") {
            100
        } else {
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_every_zero_decimal_currency() {
        for code in ZERO_DECIMAL {
            assert_eq!(Currency::from_code(code).unwrap().decimals(), 0, "{code}");
        }
    }

    #[test]
    fn formats_amounts() {
        for (code, amount, expected) in [
            ("USD", 5, "0.05 USD"),
            ("USD", 2400, "24.00 USD"),
            ("USD", 99_999, "999.99 USD"),
            ("USD", 123_456_789, "1,234,567.89 USD"),
            ("JPY", 2400, "2,400 JPY"),
            ("ISK", 240_000, "2,400 ISK"),
        ] {
            let currency = Currency::from_code(code).unwrap();
            assert_eq!(currency.format(amount), expected);
        }
    }

    #[test]
    fn ignores_case_and_rejects_unknown_codes() {
        assert_eq!(Currency::from_code("usd"), Some(Currency::USD));
        assert_eq!(Currency::from_code("XXX"), None);
        assert_eq!(Currency::from_code("€"), None);
    }
}
