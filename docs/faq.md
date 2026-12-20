# Questions and answers

## What is Microshopic?

Microshopic is an open-source shop for people who sell up to 20 products. Each product is a text file with pictures next to it, in a Git repo of your own. Cloudflare hosts the website, and customers pay on Stripe's page. There is no server, database or admin page to look after.

## What does a shop cost?

Microshopic is free, with the MIT license, and takes no share of your sales. These can cost something:

- **Hosting:** Cloudflare's free plan is enough for most small shops. It serves the pages [free and without a limit](https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/), and includes [100,000 Worker requests a day](https://developers.cloudflare.com/workers/platform/pricing/). Microshopic uses one only when a customer checks out.
- **Payments:** Stripe charges a [fee for each payment](https://stripe.com/pricing). It depends on your country and the card. [Stripe Tax](tax.md) costs extra, if you use it.
- **Your own domain**, if you want one. The free `workers.dev` address works too.

## Is it an alternative to Shopify?

For a few products, yes. For a growing business, probably not. Microshopic has no monthly fee, and the whole shop is files that you own. In return, it leaves out much of what a hosted shop does:

| | Microshopic | Hosted shop, such as Shopify |
|---|---|---|
| Monthly fee | None | Usually yes |
| Products | Up to 20 | Many |
| How you edit it | Text files, for example on GitHub's website | Admin page |
| Stock count and customer accounts | No | Usually yes |
| Orders | In your Stripe account | In the shop's admin page |
| Where the shop's files are | In your own Git repo | With the provider |

## Do I need to know how to code?

No, but you edit text files. You can do that on GitHub's or GitLab's website, without installing anything. If you make a mistake, the live shop stays as it was, and the build log [explains how to fix it](check.md).

## What can I sell with it?

Physical things that you ship. Customers choose a country in the cart, and Stripe asks for their address. Microshopic doesn't deliver downloads, sell subscriptions, or offer sizes and colors of one product. You can add each size or color as its own product.

## Can I sell one-off items?

Yes. Microshopic has no stock count, so set `status = "sold"` in the product's file when it's gone. Until you do, a second customer could still buy it. You can then refund the payment in Stripe.

## Can I add the shop to a website I already have?

Yes. You can [show it in a frame](embed.md), link to it, or give it an address of its own, such as [`shop.example.com`](domain.md).

## Is it ready for a real shop?

Microshopic is in early development. Checkout is tested in Stripe's test mode, but not yet with real payments. Place an order yourself before you open your shop, and check that it arrives in Stripe. You can also try the [demo shop](https://demo.microshopic.com).
