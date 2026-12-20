# Shop settings

`shop.toml` has the shop's name, its currency, how prices relate to tax, and what shipping costs:

```toml
name = "Mug shop"
currency = "USD"
tax = "included"

[shipping]
US = "5.00"
CA = "6.00"
OTHER = "15.00"
```

The currency is a three-letter code that [Stripe supports](https://docs.stripe.com/currencies). `tax` and `theme` are optional, see [Tax](tax.md) and [Themes](themes.md).

## Shipping

Below `[shipping]`, each line is a [two-letter country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) and the price of shipping one order there, however many items it has. The United Kingdom is `GB`.

- `OTHER` is the price for every country that isn't listed. Leave it out to ship only to the listed countries.
- `"0"` means free shipping.

Customers choose their country in the cart, and can then only enter an address in that country.
