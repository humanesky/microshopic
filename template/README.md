# My shop

This repo is your shop. Edit the files here, and the shop follows. It runs on [Microshopic](https://microshopic.com) and Cloudflare, with payments through Stripe Checkout.

> **Microshopic is in early development.** You can sell with a live Stripe key, but at your own risk: we take no responsibility for problems or losses. We have tested checkout in Stripe's test mode, but not yet with real payments. Before you open your shop, place an order yourself and check that it arrives in Stripe.

## Change your shop

You can edit everything on your git platform's website. If Cloudflare is connected to this repo, each change you commit to the main branch goes live by itself.

| To | Do this |
|---|---|
| Change the shop's name, currency, tax or shipping prices | Edit `shop.toml` |
| Add a logo | Upload it as `logo.png` or `logo.jpg`, next to `shop.toml`. To hide the typed name, add `show-shop-name = false` to `shop.toml`, above `[shipping]` |
| Link to your own website in the footer | Add `homepage = "https://example.com"` to `shop.toml`, above `[shipping]` |
| Show the shop on another website | Follow the [guide for embedding](https://microshopic.com/docs/embed) |
| Change the look | Set `theme` in `shop.toml` to `"default"`, `"paper"` or `"night"`. These are files in `themes/`, and you can change them. All except `default` load fonts from Google, which then sees your customers' IP addresses |
| Make your own theme | Edit `themes/_custom.tokens.json` and set `theme = "_custom"` in `shop.toml`. The [theme guide](https://microshopic.com/docs/themes) explains the settings |
| Change a product | Edit its `product.md` in `products/` |
| Add a product | Add a folder to `products/` with a `product.md` file. The folder name becomes the product's address. |
| Add pictures | Upload JPEG or PNG files to the product's folder. `main.png` or `main.jpg` is shown first. |
| Mark a product as sold | Set `status = "sold"` in its `product.md` |
| Change a page, such as About | Edit its file in `pages/` |
| Add a page | Add a file such as `shipping_and_returns.md` to `pages/`. The menu shows it as "Shipping and returns". |

These are the themes:

| `"default"` | `"paper"` | `"night"` |
|---|---|---|
| ![A white shop page with black text](https://raw.githubusercontent.com/humanesky/microshopic/main/docs/images/theme-default.png) | ![A cream shop page with serif letters](https://raw.githubusercontent.com/humanesky/microshopic/main/docs/images/theme-paper.png) | ![A dark shop page with light text](https://raw.githubusercontent.com/humanesky/microshopic/main/docs/images/theme-night.png) |

A product file looks like this:

```markdown
+++
name = "Blue mug"
price = "24.00"
+++

Hand-thrown stoneware, 350 ml.
```

The [product file guide](https://microshopic.com/docs/products) lists all the settings.

## Use your own domain

In Cloudflare, open your Worker, then **Settings > Domains & Routes > Add > Custom Domain**, and enter an address such as `shop.example.com`. The domain has to be [active in the same Cloudflare account](https://developers.cloudflare.com/dns/zone-setups/). Cloudflare then sets up the DNS record and the certificate. Nothing in this repo has to change, and the `workers.dev` address keeps working too.

## Before you start selling

- If you started with a Stripe test key, [change it to your live key](https://microshopic.com/docs/checkout#from-test-to-live). Until then, nobody can pay you.
- Replace the example texts in `pages/`. Every shop needs `about.md`, `privacy.md` and `terms.md`. What they have to say depends on where you sell.
- Decide whether customers can pay in their own currency. Stripe can convert your prices on its payment page, at an exchange rate that includes a fee of 2-4%. You can turn this on or off in [Stripe's settings](https://dashboard.stripe.com/settings/adaptive-pricing).

## Update Microshopic

Your shop stays on the version in `package.json` until you change it.

- **On GitHub**, Dependabot opens a pull request a few days after a new version comes out. It says what's new. If Cloudflare is connected to this repo, it adds a check and a link to a preview of your shop. Checkout doesn't work in the preview, because it doesn't get your live shop's Stripe key. If the check passes and the preview looks right, merge the pull request.
- **Anywhere else**, run `npm install --save-exact microshopic@latest` and commit the result.

To undo an update, revert that commit.

## If something is wrong

A mistake in a file stops the update, and your live shop stays as it was. The error names the file and the line, and explains how to fix it. Look for it in the Cloudflare build log or, on GitHub, in the **Actions** tab.

## Keep your Stripe key out of this repo

Store the key only in Cloudflare, as a secret named `STRIPE_SECRET_KEY`: open your Worker, then **Settings > Variables and Secrets**. If a key ever ends up in a file here, replace it in Stripe. Deleting the file isn't enough, because the repo keeps its history.

We recommend making this repo private. In a public one, anyone can see hidden products, old prices and any location data in your original photos.
