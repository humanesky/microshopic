# Get started

Your shop is a small Git repo with a few text files and your pictures. You can edit all of it on GitHub's or GitLab's website, without installing anything. To see one first, visit the [demo shop](https://demo.microshopic.com).

> **Microshopic is in early development.** You can sell with a live Stripe key, but at your own risk: we take no responsibility for problems or losses. We have tested checkout in Stripe's test mode, but not yet with real payments. Before you open your shop, place an order yourself and check that it arrives in Stripe.

## What you need

- A [Cloudflare](https://dash.cloudflare.com/sign-up) account, which hosts the shop
- A [GitHub](https://github.com/signup) or GitLab account, which keeps its files
- A [Stripe](https://dashboard.stripe.com/register) account and its [secret key](checkout.md#your-stripe-key). To sell, you need a live key. To try things out first, use a test key

## Create the shop

[![Deploy to Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/humanesky/microshopic/tree/main/template)

1. Click the button, and sign in to Cloudflare and your Git account.
2. Choose a name for your shop's repo and make the repo private. In a public one, anyone can see hidden products, old prices and any location data in your original photos. The project name becomes the start of your shop's free `workers.dev` address.
3. Enter your Stripe key and deploy.

Your shop is now online, with an example product and example pages.

## Make it yours

Open your new repo. This is what's in it:

| File or folder | What it does |
|---|---|
| `shop.toml` | The [name, currency and shipping prices](settings.md) |
| `products/` | One folder for each [product](products.md), with its text and pictures |
| `pages/` | [Pages](pages.md) such as About, Privacy and Terms |
| `themes/` | The [looks](themes.md) you can choose from or change |
| `package.json` | The [version of Microshopic](updates.md) your shop uses |
| `wrangler.jsonc` | How Cloudflare runs the shop. You don't need to change it |

Each change on the `main` branch goes live by itself, usually within a minute. If the build finds a problem, such as a missing quote mark, your live shop stays as it was, and the build log in Cloudflare [explains how to fix it](check.md). It can't notice a price that's wrong but written correctly.

## Before you start selling

- If you started with a Stripe test key, [change it to your live key](checkout.md#from-test-to-live). Until then, nobody can pay you.
- Replace the example texts in `pages/`. What they have to say depends on where you sell.
- Decide how your prices relate to [tax](tax.md).
- Decide whether customers can pay in their own currency. Stripe can convert your prices on its payment page, at an exchange rate that includes a fee of 2-4%. You can turn this on or off in [Stripe's settings](https://dashboard.stripe.com/settings/adaptive-pricing).
- Add [your own domain](domain.md), if you have one.

## Without the button

You can also copy the [`template` folder](https://github.com/humanesky/microshopic/tree/main/template) yourself and deploy it with Wrangler, from any Git platform, CI service or your own computer. You need Node.js 22 or later:

```sh
npm install
npm run build
npm run deploy
npx wrangler secret put STRIPE_SECRET_KEY
```
