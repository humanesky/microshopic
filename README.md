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

1. Each product is a folder with a Markdown file and its pictures. You can edit everything on your git platform's website. The gallery shows every picture in the folder. The main picture is `main.png`, then `main.jpg`, or the first one alphabetically if there is neither.
2. A native Rust build tool validates the content, resizes the pictures and generates a static site, plus a product catalog for the Worker. If something is wrong, the build fails with the file, the line and how to fix it, and the live shop stays as it was.
3. Wrangler deploys the result, so it works from Cloudflare Workers Builds, any CI service or your own computer. Cloudflare serves the static pages without invoking the Worker.
4. The cart stays in the browser and holds only SKUs and quantities. At checkout, the Worker takes prices from that catalog, creates a Stripe Checkout Session and redirects the customer to Stripe.

Planned layout:

```text
products/     one folder per product: product.md and its pictures
themes/       theme files (.tokens.json)
shop.toml     shop settings
crates/       core, build and worker (Rust)
```

## Themes

A theme is a single [Design Tokens (DTCG)](https://www.designtokens.org/) JSON file that sets colors, fonts, spacing and similar values. Remote fonts are listed in the same file and can load only from hosts allowed in `shop.toml`.

## License

[MIT](LICENSE)
