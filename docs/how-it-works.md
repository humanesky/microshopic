# How it works

The repo says what is for sale, and Stripe records what sold. Products are not synced between them.

1. Each product is a folder with a Markdown file and its pictures. You can edit everything on your git platform's website.
2. A native Rust build tool validates the content, resizes the pictures and generates a static site, plus a product catalog for the Worker. If something is wrong, the build fails with the file, the line and how to fix it, and the live shop stays as it was.
3. Wrangler deploys the result, so it works from Cloudflare Workers Builds, any CI service or your own computer. Cloudflare serves the static pages without invoking the Worker.
4. The cart stays in the browser and holds only SKUs and quantities. At checkout, the Worker takes prices from that catalog, creates a Stripe Checkout Session and redirects the customer to Stripe.

## What belongs where

| Your shop repo | The `microshopic` package |
|---|---|
| `shop.toml`, `products/`, `pages/` and `themes/` | Build tool, page layout and Worker |
| `package.json` and `wrangler.jsonc`, which connect the two | Prebuilt, so you don't need Rust |

## What it leaves out

Microshopic is for simple listings with pictures and a checkout. These limits are deliberate:

- **Up to 20 products.**
- **No stock count, customer accounts, database or admin page.** A purchase doesn't change the shop, so it isn't made for one-off items. When a product runs out, you mark it as sold in its file.
- **Themes change style only.** The layout is always the same.
