# Microshopic

A tiny open-source shop for Cloudflare. Products live in the repo, a small Rust Worker creates Stripe Checkout Sessions, and Stripe keeps the sales records.

> **Status: early development.** Building a shop, the cart and checkout work, but checkout has only been tested in a Stripe sandbox. Parts marked as planned don't exist yet.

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

[![Deploy to Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/humanesky/microshopic/tree/main/template)

You don't need to fork this repo to run a shop. Your shop is its own small repo, made from the [`template`](template) folder, and Microshopic is an [npm package](https://www.npmjs.com/package/microshopic) that it uses:

| Your shop repo | The `microshopic` package |
|---|---|
| `shop.toml`, `products/`, `pages/` and `themes/` | Build tool, page layout and Worker |
| `package.json` and `wrangler.jsonc`, which connect the two | Prebuilt, so you don't need Rust |

**To install**, use the "Deploy to Cloudflare" button above. You need a Cloudflare account, a GitHub or GitLab account, and a [Stripe sandbox](https://docs.stripe.com/sandboxes) key.

1. Choose a name for your shop's repo and make the repo private. The project name becomes the start of your shop's free `workers.dev` address.
2. Enter your Stripe key and deploy.
3. Edit the products, pages and `shop.toml` in your new repo. Each change on the `main` branch goes live by itself, usually within a minute. If the build finds a problem, such as a missing quote mark, your live shop stays as it was, and the build log in Cloudflare explains how to fix it. It can't notice a price that's wrong but written correctly.

**To use your own domain**, deploy first. In Cloudflare, open your Worker, then **Settings > Domains & Routes > Add > Custom Domain**, and enter an address such as `shop.example.com`. The domain has to be [active in the same Cloudflare account](https://developers.cloudflare.com/dns/zone-setups/). Cloudflare then sets up the DNS record and the certificate. Nothing in your repo has to change, and the `workers.dev` address keeps working too.

**To change the look**, set `theme` in `shop.toml`. New shops use `"default"`:

| `"default"` | `"paper"` | `"night"` |
|---|---|---|
| ![A white shop page with black text](docs/images/theme-default.png) | ![A cream shop page with serif letters](docs/images/theme-paper.png) | ![A dark shop page with light text](docs/images/theme-night.png) |

[Themes](#themes) explains how to make your own.

You can also copy the `template` folder yourself and deploy it with Wrangler from anywhere. The [demo shop](https://github.com/humanesky/microshopic-demo) shows a shop with more products.

**To update**, change the version of the package. Each shop uses one exact version, so it changes only when you choose to update:

- **On GitHub**, Dependabot looks every week for a new version that is at least 3 days old, and opens a pull request that says what's new. If Cloudflare is connected to the repo, it adds a check and a preview of your shop with the new version. Checkout doesn't work in the preview, because it doesn't get your live shop's Stripe key. Merging the pull request updates your shop. If Cloudflare's check fails in a shop from before December 19, 2026, add `"previews": {},` to its `wrangler.jsonc`, as in the [template](template/wrangler.jsonc).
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

## Pages

Each Markdown file in the `pages` folder becomes a page with a link in the menu at the top. Every shop needs these three:

| File | What to write |
|---|---|
| `about.md` | Who runs the shop and how to contact you |
| `privacy.md` | What you do with customers' personal data |
| `terms.md` | Your terms of sale: who sells, payment, delivery, returns and refunds |

You can add more, such as `shipping_and_returns.md`. The file name becomes the link, with spaces instead of underscores and a capital first letter: "Shipping and returns". The address is `/shipping-and-returns`.

The menu shows About, Privacy and Terms first, then the other pages alphabetically. Links that don't fit on the screen move under "More…".

Pages are only text, without `+++` settings. If a page doesn't have its own `# Heading`, it gets its name as the heading. Pictures go in the same folder, and the same Markdown rules apply as for product descriptions. The `pages` folder can't have subfolders, and a `README.md` in it is ignored.

The texts in `template/pages` are examples, not legal advice. What you have to tell customers depends on where you sell.

## Shop settings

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

The currency is a three-letter code that [Stripe supports](https://docs.stripe.com/currencies). `tax` and `theme` are optional, see [Tax](#tax) and [Themes](#themes).

Below `[shipping]`, each line is a [two-letter country code](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2) and the price of shipping one order there, however many items it has. The United Kingdom is `GB`.

- `OTHER` is the price for every country that isn't listed. Leave it out to ship only to the listed countries.
- `"0"` means free shipping.

Customers choose their country in the cart, and can then only enter an address in that country.

## Checking a shop

`microshopic check` finds every problem in a shop and explains how to fix it. Run it in your shop's folder:

```sh
npx microshopic check
```

```text
products/blue-mug/product.md, line 3
  The price must be in quotes
  Write it like this: price = "24.00"
```

On GitHub Actions, the problems also show up on the lines they refer to.

## Building a shop

`microshopic build` checks the shop, then writes the website to the `.microshopic/site` folder:

```sh
npx microshopic build
```

It has the shop page, a page for each product, the cart, your own pages and the pictures. Pictures are turned the right way up and resized, and their metadata, such as the location, is removed.

Hidden products are left out completely. Sold products keep their page but can't be bought. If the check finds a problem, the earlier build is removed, so it can't be deployed by mistake.

The original pictures stay in your repo with their metadata. If the repo is public, remove the location from photos before you upload them.

## Cart and checkout

Customers can order up to 10 of each product. The cart is stored in their browser until they pay on Stripe's page. `site/catalog.json` lists what is for sale, and the Worker in `crates/worker` takes every name and price from it, never from the customer.

The Worker needs a Stripe secret key as a Cloudflare secret named `STRIPE_SECRET_KEY`. Use a [sandbox](https://docs.stripe.com/sandboxes) key until you're ready to sell.

Stock isn't counted: two customers can buy the same one-off item before you mark it as sold. Refund one of them in Stripe.

### Tax

[Stripe Tax](https://docs.stripe.com/tax/set-up) can calculate tax from the customer's address. `tax` in `shop.toml` says how your prices, including shipping, relate to it:

| Setting | What customers pay |
|---|---|
| `tax = "included"` (default) | Exactly the prices on your pages. Stripe works out how much of that is tax |
| `tax = "added"` | The prices on your pages plus tax. The cart says "plus tax", and Stripe's page shows the amount |

The rest is set up in Stripe's [tax settings](https://dashboard.stripe.com/settings/tax): turn on Stripe Tax, choose the kind of product you sell, and add the places where you're registered to collect tax. Stripe calculates no tax for other places, and charges a fee for using Stripe Tax. Registering and paying the tax remain your job.

- **With `"included"`**, checkout also works without Stripe Tax, but then no tax is calculated.
- **With `"added"`**, set up Stripe Tax first. Without it, customers can't check out.

Stripe Tax isn't available to businesses in [every country](https://docs.stripe.com/tax/supported-countries).

## Themes

> Themes need version 0.3.0 or later of the `microshopic` package.

`theme` in `shop.toml` chooses a file from the `themes` folder of your shop. New shops have `"default"`, `"paper"` and `"night"`:

```toml
theme = "paper"
```

To make your own, start from `themes/_custom.tokens.json`. A theme is one file that sets colors, fonts, spacing and round corners. It follows the [Design Tokens](https://www.designtokens.org/) format, so AI assistants and design tools can write it. The [theme guide](docs/themes.md) lists all the settings and has a complete example.

The build fails if something in a theme is wrong, and warns about colors that are hard to read.

## Development

You need a stable Rust toolchain with the `wasm32-unknown-unknown` target. CI runs these checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p microshopic-worker --target wasm32-unknown-unknown
cargo run -- build template
```

### Releasing

The `npm` folder holds the npm package. The release workflow builds the Worker and the build tool for Linux, macOS and Windows, then tries the package on each system. It also runs on pull requests that change the package, without publishing, and they can only be merged when it passes.

1. In a pull request, change `version` in `npm/package.json` and add `notes/<version>.md`. Write the notes for shop owners: what's new, and first of all whether they have to change anything. Dependabot shows them in the pull request that updates a shop.
2. After merging it, push a tag with the same version, such as `v0.1.0`.
3. When the workflow has finished, approve the new version under **Staged Packages** on npmjs.com. It isn't public until then. The workflow has already published the notes as a GitHub release, so approve it soon.
4. Change the version in `template`, so new shops start with it: run `npm install --save-exact microshopic@latest` there and open a pull request. Anything in the template that needs the new version goes in the same pull request.

npm trusts the workflow directly, so no npm token is stored on GitHub. This has to be set up once:

1. Publish the first version by hand, because npm needs an existing package. The workflow's `package` artifact has the tested file.
2. In the package's settings on npmjs.com, add a trusted publisher for GitHub Actions with the organization `humanesky`, the repository `microshopic` and the workflow `release.yml`. Don't allow `npm publish`, so every release needs approval.
3. Release the next version within 2 days, or npm removes the trusted publisher.

## License

[MIT](LICENSE)
