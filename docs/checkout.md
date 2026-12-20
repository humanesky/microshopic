# Cart and checkout

Customers can order up to 10 of each product. The cart is stored in their browser until they pay on Stripe's page. The checkout takes every name and price from your shop's files, never from the customer.

Stock isn't counted: two customers can buy the same one-off item before you mark it as sold. Refund one of them in Stripe.

Payments, receipts, refunds and the list of orders are all in your Stripe account. Microshopic keeps no records of its own.

## Your Stripe key

The checkout needs a Stripe key, stored in Cloudflare as a secret named `STRIPE_SECRET_KEY`. Use a [sandbox](https://docs.stripe.com/sandboxes) key for now. It starts with `sk_test_` or `rk_test_`.

To add or change it, open your Worker in Cloudflare, then **Settings > Variables and Secrets**. Select **Deploy** at the end, or the shop keeps using the old key.

Never put the key in a file in your repo. If that happens, replace the key in Stripe. Deleting the file isn't enough, because the repo keeps its history.
