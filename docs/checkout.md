# Cart and checkout

Customers can order up to 10 of each product. The cart is stored in their browser until they pay on Stripe's page. The checkout takes every name and price from your shop's files, never from the customer.

Stock isn't counted, and a purchase doesn't change the shop. A product stays for sale until you [mark it as sold](products.md#sold-and-hidden-products), so Microshopic isn't made for one-off items. If someone buys a product that has run out, refund them in Stripe.

Payments, receipts, refunds and the list of orders are all in your Stripe account. Microshopic keeps no records of its own.

## Your Stripe key

The checkout needs a secret key from your Stripe account. There are two kinds:

| Key | Starts with | What it does |
|---|---|---|
| Live | `sk_live_` or `rk_live_` | Takes real payments. Your shop needs this one to sell |
| Test | `sk_test_` or `rk_test_` | Takes only [test cards](https://docs.stripe.com/testing), so no money moves. Good for trying out the shop |

You find the live key in Stripe under [API keys](https://dashboard.stripe.com/apikeys), after Stripe has activated your account for payments. Test keys come from a [sandbox](https://docs.stripe.com/sandboxes). The key that starts with `pk_` is a different one and doesn't work here.

Keys that start with `rk_` are restricted: they can do only what you allow. Give the key **write** permission for **Checkout Sessions**, or customers can't check out. We haven't tested yet whether that's enough in every case, so place a test order.

You enter the key when you create the shop. Cloudflare stores it as a secret named `STRIPE_SECRET_KEY`.

### From test to live

1. In Cloudflare, open your Worker, then **Settings > Variables and Secrets**.
2. Replace the value of `STRIPE_SECRET_KEY` with your live key.
3. Select **Deploy**, or the shop keeps using the old key.
4. Place a small order yourself and pay with a real card. Check that it's in Stripe, then refund it there.

A sandbox has its own settings. If you use [Stripe Tax](tax.md), also set it up in your live account.

### Keep it secret

Anyone with your live key can use your Stripe account. Never put it in a file in your repo. If that happens, replace the key in Stripe. Deleting the file isn't enough, because the repo keeps its history.
