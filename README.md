# Microshopic

A tiny open-source shop for Cloudflare. Products live in the repo, a small Rust Worker creates Stripe Checkout Sessions, and Stripe keeps the sales records.

> **Status: early development.** So far you can write products, check them and build the shop's pages, but there is no cart or checkout yet. This README describes the planned v1, and the name may still change.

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

## Installing and updating

> Planned. There is no package or template yet.

You won't need to fork this repo to run a shop. Your shop will be its own small repo, made from a template, and Microshopic will be an npm package that it uses:

| Your shop repo | The `microshopic` package |
|---|---|
| `shop.toml`, `products/` and your own themes | Build tool, page layout, Worker and built-in themes |
| `package.json` and `wrangler.jsonc`, which connect the two | Prebuilt, so you don't need Rust |

**To install**, use the "Deploy to Cloudflare" button, which copies the template to your GitHub or GitLab account. Add your Stripe key, then edit your products. You can also copy the template yourself and deploy it with Wrangler from anywhere.

**To update**, change the version of the package. Each shop uses one exact version, so it changes only when you choose to update:

- **On GitHub**, the template sets up Dependabot to open a pull request for each new version. The pull request checks your products with that version, and merging it updates your shop.
- **Anywhere else**, run `npm install --save-exact microshopic@latest` and commit the result, or use a tool such as Renovate.

To undo an update, revert the commit. A release that needs changes to your product files or settings will be a new major version, and `microshopic check` will explain what to change.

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

The folder name is the product's SKU and its address, so it can only have lowercase letters a-z, numbers and single hyphens. Pictures go in the same folder or its subfolders: at most 6 per product, as JPEG or PNG, up to 5 MB and 64 megapixels each.

The description is Markdown without HTML. It can show a picture from the product's folder with `![What it shows](photo.jpg)`. Links start with `https://`, `http://`, `mailto:` or `tel:`, or with `/` for a page of the shop, such as `/blue-mug`.

## Shop settings

`shop.toml` has the shop's name, its currency and what shipping costs:

```toml
name = "Mug shop"
currency = "USD"

[shipping]
US = "5.00"
CA = "6.00"
OTHER = "15.00"
```

The currency is a three-letter code that [Stripe supports](https://docs.stripe.com/currencies).

Below `[shipping]`, each line is a [two-letter country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) and the price of shipping one order there, however many items it has. The United Kingdom is `GB`.

- `OTHER` is the price for every country that isn't listed. Leave it out to ship only to the listed countries.
- `"0.00"` means free shipping.

Customers will choose their country in the cart, before they pay.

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

## Building a shop

`microshopic build` checks the shop, then writes it to the `.microshopic` folder:

```sh
cargo run --release -- build examples/shop
```

- `site/` has the shop page, a page for each product and the pictures. Pictures are turned the right way up and resized, and their metadata, such as the location, is removed.
- `catalog.json` lists what is for sale, with prices in the currency's smallest unit. The Worker will use it at checkout.

Hidden products are left out completely. Sold products keep their page but aren't in the catalog. If the check finds a problem, the earlier build is removed, so it can't be deployed by mistake.

The original pictures stay in your repo with their metadata. If the repo is public, remove the location from photos before you upload them.

## Themes

> Planned. For now, every shop has the same default style.

A theme is a single [Design Tokens (DTCG)](https://www.designtokens.org/) JSON file that sets colors, fonts, spacing and similar values. Remote fonts are listed in the same file and can load only from hosts allowed in `shop.toml`.

## Development

You need a stable Rust toolchain. CI runs these checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -- build examples/shop
```

## License

[MIT](LICENSE)
