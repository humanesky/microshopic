# Microshopic

A tiny open-source shop for Cloudflare. Products live in the repo, a small Rust Worker creates Stripe Checkout Sessions, and Stripe keeps the sales records.

> **Status: design stage.** There is no code to run yet. This README describes the planned v1, and the name may still change.

## Scope

Microshopic is for simple listings with pictures and a checkout.

- **Max 20 products.** The build fails above that.
- **No inventory, accounts, database or admin UI.** To mark a one-off item as sold, you commit the change.
- **Stripe Checkout** handles payment, tax, shipping, receipts and sales records.
- **Themes change style only.** Layout and HTML structure are fixed.

## How it will work

The repo says what is for sale, and Stripe records what sold. Products are not synced between them.

1. You describe products as Markdown or JSON files and add their images.
2. A native Rust build tool validates the content and generates a static site, plus a product catalog embedded in the Worker.
3. Cloudflare serves the static pages without invoking the Worker.
4. The cart stays in the browser and holds only SKUs and quantities. At checkout, the Worker takes prices from its embedded catalog, creates a Stripe Checkout Session and redirects the customer to Stripe.

Planned layout:

```text
products/     product files (.md or .json)
images/       product pictures
themes/       theme files (.tokens.json)
shop.toml     shop settings
crates/       core, build and worker (Rust)
```

## Themes

A theme is a single [Design Tokens (DTCG)](https://www.designtokens.org/) JSON file that sets colors, fonts, spacing and similar values. Remote fonts are listed in the same file and can load only from hosts allowed in `shop.toml`.

## License

[MIT](LICENSE)
