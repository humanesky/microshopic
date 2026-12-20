<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/static/img/logotype-dark.svg">
  <img src="website/static/img/logotype.svg" alt="Microshopic" width="360">
</picture>

# Microshopic

A tiny open-source shop for Cloudflare. Products live in the repo, a small Rust Worker creates Stripe Checkout Sessions, and Stripe keeps the sales records.

**Website and documentation: [microshopic.com](https://microshopic.com)**. Try the [demo shop](https://demo.microshopic.com).

> **Status: early development.** Building a shop, the cart and checkout work. Checkout is tested in Stripe's test mode, but not yet with real payments. You can sell with a live Stripe key, but at your own risk: we take no responsibility for problems or losses.

## Scope

Microshopic is for simple listings with pictures and a checkout.

- **Max 20 products.** The build fails above that.
- **No inventory, accounts, database or admin UI.** A purchase doesn't change the shop, so it isn't made for one-off items. When a product runs out, you mark it as sold in its file.
- **Stripe Checkout** handles payment, tax, shipping, receipts and sales records.
- **Themes change style only.** Layout and HTML structure are fixed.

## Start a shop

[![Deploy to Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/humanesky/microshopic/tree/main/template)

You need a Cloudflare account, a GitHub or GitLab account, and a [Stripe key](https://microshopic.com/docs/checkout#your-stripe-key): a live key to sell, or a test key to try it out. You don't need to fork this repo: the button makes a small repo for your shop from the [`template`](template) folder, and Microshopic is an [npm package](https://www.npmjs.com/package/microshopic) that it uses. [Get started](https://microshopic.com/docs/start) explains each step.

A product is a folder with pictures and a text file like this:

```markdown
+++
name = "Blue mug"
price = "24.00"
+++

Hand-thrown stoneware, 350 ml. Dishwasher safe.
```

New shops can choose from three looks, or make their own:

| `"default"` | `"paper"` | `"night"` |
|---|---|---|
| ![A white shop page with black text](docs/images/theme-default.png) | ![A cream shop page with serif letters](docs/images/theme-paper.png) | ![A dark shop page with light text](docs/images/theme-night.png) |

## Documentation

- [Get started](https://microshopic.com/docs/start)
- Your shop: [products](https://microshopic.com/docs/products), [pages](https://microshopic.com/docs/pages), [settings and shipping](https://microshopic.com/docs/settings), [themes](https://microshopic.com/docs/themes)
- Selling: [cart and checkout](https://microshopic.com/docs/checkout), [tax](https://microshopic.com/docs/tax)
- Running it: [your own domain](https://microshopic.com/docs/domain), [updates](https://microshopic.com/docs/updates), [finding mistakes](https://microshopic.com/docs/check)
- [How it works](https://microshopic.com/docs/how-it-works)
- [Questions and answers](https://microshopic.com/docs/faq): costs, what you can sell, and how it compares

## Development

You need a stable Rust toolchain with the `wasm32-unknown-unknown` target. CI runs these checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p microshopic-worker --target wasm32-unknown-unknown
cargo run -- build template
```

The documentation in `docs` is also the website, which is in the `website` folder and made with [Docusaurus](https://docusaurus.io/). It needs Node.js 24:

```sh
cd website
npm ci
npm start
```

A new page in `docs` also goes into `website/sidebars.js`.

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
