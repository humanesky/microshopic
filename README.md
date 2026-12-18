# Microshopic

A tiny open-source shop for Cloudflare. Products live in the repo, a small Rust Worker creates Stripe Checkout Sessions, and Stripe keeps the sales records.

> **Status: early development.** So far you can write products and check them, but there is no shop to run yet. This README describes the planned v1, and the name may still change.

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

## Product files

Each product has a `products/<sku>/product.md` file. The settings go between two `+++` lines, and the description goes below them:

```markdown
+++
name = "Blue mug"
price = "24.00"
status = "available"
order = 10
+++

Hand-thrown stoneware, 350 ml. Dishwasher safe.
```

| Setting | Required | Value |
|---|---|---|
| `name` | yes | Text in straight quotes |
| `price` | yes | Number in quotes, with a dot for decimals and no currency symbol |
| `status` | no | `"available"` (default), `"sold"` or `"hidden"` |
| `order` | no | Whole number without quotes, for sorting the shop page |

The settings are [TOML](https://toml.io/), with each setting on its own line.

The folder name is the product's SKU and its address, so it can only have lowercase letters a-z, numbers and single hyphens. Pictures go in the same folder or its subfolders: at most 6 per product, as JPEG or PNG, up to 5 MB each.

The description is Markdown without HTML. It can show a picture from the product's folder with `![What it shows](photo.jpg)`.

## Shop settings

`shop.toml` has two required settings:

```toml
name = "Mug shop"
currency = "USD"
```

The currency is a three-letter code that [Stripe supports](https://docs.stripe.com/currencies).

## Checking a shop

`microshopic check` finds every problem in a shop and explains how to fix it. There is no release yet, so run it from a clone of this repo:

```sh
cargo run -- check examples/shop
```

```text
products/blue-mug/product.md, line 3
  The price must be in quotes
  Write it like this: price = "24.00"
```

On GitHub Actions, the problems also show up on the lines they refer to.

## Themes

A theme is a single [Design Tokens (DTCG)](https://www.designtokens.org/) JSON file that sets colors, fonts, spacing and similar values. Remote fonts are listed in the same file and can load only from hosts allowed in `shop.toml`.

## Development

You need a stable Rust toolchain. CI runs these checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -- check examples/shop
```

## License

[MIT](LICENSE)
