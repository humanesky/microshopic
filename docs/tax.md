# Tax

[Stripe Tax](https://docs.stripe.com/tax/set-up) can calculate tax from the customer's address. `tax` in `shop.toml` says how your prices, including shipping, relate to it:

| Setting | What customers pay |
|---|---|
| `tax = "included"` (default) | Exactly the prices on your pages. Stripe works out how much of that is tax |
| `tax = "added"` | The prices on your pages plus tax. The cart says "plus tax", and Stripe's page shows the amount |

The rest is set up in Stripe's [tax settings](https://dashboard.stripe.com/settings/tax): turn on Stripe Tax, choose the kind of product you sell, and add the places where you're registered to collect tax. Stripe calculates no tax for other places, and charges a fee for using Stripe Tax. Registering and paying the tax remain your job.

- **With `"included"`**, checkout also works without Stripe Tax, but then no tax is calculated.
- **With `"added"`**, set up Stripe Tax first. Without it, customers can't check out.

Stripe Tax isn't available to businesses in [every country](https://docs.stripe.com/tax/supported-countries).
