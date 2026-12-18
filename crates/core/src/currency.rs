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
    fn ignores_case_and_rejects_unknown_codes() {
        assert_eq!(Currency::from_code("usd"), Some(Currency::USD));
        assert_eq!(Currency::from_code("XXX"), None);
        assert_eq!(Currency::from_code("€"), None);
    }
}
