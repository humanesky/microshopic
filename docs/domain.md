# Your own domain

Every shop gets a free address, such as `my-shop.your-name.workers.dev`. To use your own domain, deploy the shop first.

1. In Cloudflare, open your Worker, then **Settings > Domains & Routes > Add > Custom Domain**.
2. Enter an address such as `shop.example.com`.

The domain has to be [active in the same Cloudflare account](https://developers.cloudflare.com/dns/zone-setups/). Cloudflare then sets up the DNS record and the certificate.

Nothing in your repo has to change, and the `workers.dev` address keeps working too.
