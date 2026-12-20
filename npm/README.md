# Microshopic

A tiny open-source shop for Cloudflare, with payments through Stripe Checkout.

> **Early development.** Checkout is tested in Stripe's test mode, but not yet with real payments. Try your shop with a test key first.

This package has what every shop uses: the build tool, the page layout and the Cloudflare Worker for checkout. Your products, pages and settings live in your own repo. Start with the [template](https://github.com/humanesky/microshopic/tree/main/template), or look at the [demo shop](https://github.com/humanesky/microshopic-demo).

```sh
npx microshopic check   # finds mistakes in your shop and explains how to fix them
npx microshopic build   # checks the shop and writes the website to .microshopic/site
```

It works on Linux, macOS and Windows, without Rust. See the [guide](https://github.com/humanesky/microshopic#readme) for product files, pages and settings.

## License

MIT. `THIRD-PARTY-LICENSES.txt` lists the licenses of the libraries inside.
