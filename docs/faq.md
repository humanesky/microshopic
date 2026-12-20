# Questions and answers

## What is Microshopic?

Microshopic is a very simple open-source shop for people who sell a few things, up to 20 products. Each product is a text file with pictures next to it, in a Git repo of your own. Cloudflare hosts the website, and customers pay on Stripe's page. There is no server, database or admin page to look after, and no stock count.

## What does a shop cost?

Microshopic is free, with the MIT license, and takes no share of your sales. These can cost something:

- **Hosting:** Cloudflare's free plan is enough for most small shops. It serves the pages [free and without a limit](https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/), and includes [100,000 Worker requests a day](https://developers.cloudflare.com/workers/platform/pricing/). Microshopic uses one only when a customer checks out.
- **Payments:** Stripe charges a [fee for each payment](https://stripe.com/pricing). It depends on your country and the card. [Stripe Tax](tax.md) costs extra, if you use it.
- **Your own domain**, if you want one. The free `workers.dev` address works too.

## Is it an alternative to Shopify or WooCommerce?

Only for a very small shop. Microshopic is much simpler than both, on purpose. The main difference is that it has **no stock count**: it doesn't know how many of a product you have left, and keeps selling until you mark the product as sold.

| | Microshopic | Shopify | WooCommerce |
|---|---|---|---|
| What it is | Files in a Git repo | Hosted service | Plugin for a WordPress site |
| Stock count | No | Yes | Yes |
| Products | Up to 20 | Many | Many |
| Sizes and colors of one product | No | Yes | Yes |
| Customer accounts | No | Yes | Yes |
| Discount codes | No | Yes | Yes |
| Where you edit it | Text files, for example on GitHub's website | Admin page | WordPress admin page |
| Where you see orders | Stripe | Admin page | WordPress admin page |
| Software | Free, open source | Monthly fee | Free, open source |
| Hosting | Cloudflare's free plan is usually enough | Included | You need hosting for WordPress |

Choose Microshopic if you sell a handful of things, such as prints or mugs that you can make again, and want nothing to look after. If you need anything else from the table, use one of the others.

## Do I need to know how to code?

No, but you edit text files. You can do that on GitHub's or GitLab's website, without installing anything. What happens after a mistake depends on its kind:

- **Mistakes in how a file is written**, such as a missing quote mark or a picture that doesn't exist, stop the update. Your live shop stays as it was, and the build log [explains how to fix it](check.md).
- **Mistakes in what you wrote**, such as a typo or `price = "2.40"` instead of `"24.00"`, go live. Microshopic can't know what you meant, and customers pay the price in the file. Look at your shop after each change, especially at the prices.

## What can I sell with it?

Physical things that you ship. Customers choose a country in the cart, and Stripe asks for their address. Microshopic doesn't deliver downloads, sell subscriptions, or offer sizes and colors of one product. You can add each size or color as its own product.

## Can I sell one-off items?

No, Microshopic isn't made for that. A purchase doesn't change the shop: the product stays for sale until you edit its file. Until then, other customers can buy the same item, and you'd have to refund them. Sell things that you have enough of, or can make again.

## Can I add the shop to a website I already have?

Yes. You can [show it in a frame](embed.md), link to it, or give it an address of its own, such as [`shop.example.com`](domain.md).

## Does it work with GitLab?

It should, but we have only tested it with GitHub. Cloudflare supports [gitlab.com](https://developers.cloudflare.com/workers/ci-cd/builds/git-integration/gitlab-integration/), but not a GitLab server of your own. One thing is different: GitHub can suggest [updates](updates.md) by itself, and on GitLab you change the version yourself or set up Renovate.

## Is it safe?

It's built so that your shop never handles card details, and so that customers can't change prices:

1. The cart is stored in the customer's browser and holds only the folder names of the products, such as `blue-mug`, and quantities.
2. At checkout, the browser sends the cart and the chosen country to a small program on Cloudflare, the Worker. It takes the prices from your shop's files, so changing a price in the browser has no effect.
3. The Worker asks Stripe for a payment page and sends the customer there. They enter their card and address on Stripe's page, and your shop never sees them.

**Your Stripe key** is stored in Cloudflare as an [encrypted secret](https://developers.cloudflare.com/workers/configuration/secrets/). Cloudflare doesn't show it again after you save it. It isn't in your repo or on your pages. Only the Worker uses it, and sends it only to Stripe. We never receive it.

Some of it depends on you:

- Never put the key [in a file in your repo](checkout.md#keep-it-secret).
- Turn on two-factor authentication for Stripe, Cloudflare and GitHub or GitLab. Anyone who can change your repo or your Worker can change your shop, and could get the key.
- A [restricted key](checkout.md#your-stripe-key) limits what someone could do with it.

The [source code](https://github.com/humanesky/microshopic) is open, so anyone can check this. Nobody independent has audited its security.

## Is it ready for a real shop?

Yes, at your own risk. You can use it with a live Stripe key and take real payments, but Microshopic is in early development, and we take no responsibility for problems or losses. The [MIT license](https://github.com/humanesky/microshopic/blob/main/LICENSE) says the same: it comes without any warranty.

So far, we have tested checkout in Stripe's test mode, but not with real payments. Place an order yourself before you open your shop, and check that it arrives in Stripe. You can also try the [demo shop](https://demo.microshopic.com).
