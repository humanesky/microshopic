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

## Your homepage

Needs version 0.5.0 or newer. Every page has a footer with a link to microshopic.com. If you have a website of your own, add a link to it there. Put this line above `[shipping]`:

```toml
homepage = "https://example.com"
```

## Logo

Needs version 0.5.0 or newer. Upload your logo as `logo.png` or `logo.jpg`, next to `shop.toml`. It then appears before the shop's name on every page.

- Use a PNG with a transparent background if you can, so the logo fits every theme. SVG files don't work: export them as PNG.
- The logo is shown at most 240 pixels wide and 48 pixels high. Upload it three times that size, so it's sharp on every screen. Cut off empty space around it, or it looks too small.

If your logo already contains the shop's name, hide the typed one. Add this line above `[shipping]`:

```toml
show-shop-name = false
```

The name still appears in the browser's tab, and screen readers read it instead of the logo.

Stripe's payment page has its own logo, which you choose in [Stripe's settings](https://dashboard.stripe.com/settings/branding).

## Shipping

Below `[shipping]`, each line is a [two-letter country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) and the price of shipping one order there, however many items it has. The United Kingdom is `GB`.

- `OTHER` is the price for every country that isn't listed. Leave it out to ship only to the listed countries.
- `"0"` means free shipping.

Customers choose their country in the cart, and can then only enter an address in that country.
