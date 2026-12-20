# Updates

Microshopic is an [npm package](https://www.npmjs.com/package/microshopic) that your shop uses. The exact version is in `package.json`, so your shop changes only when you choose to update.

## On GitHub

Dependabot looks every week for a new version that is at least 3 days old, and opens a pull request that says what's new. If Cloudflare is connected to the repo, it adds a check and a preview of your shop with the new version. Checkout doesn't work in the preview, because it doesn't get your live shop's Stripe key.

If the check passes and the preview looks right, merge the pull request. That updates your shop.

If Cloudflare's check fails in a shop from before December 19, 2026, add `"previews": {},` to its `wrangler.jsonc`, as in the [template](https://github.com/humanesky/microshopic/blob/main/template/wrangler.jsonc).

## Anywhere else

Run this and commit the result, or use a tool such as Renovate:

```sh
npm install --save-exact microshopic@latest
```

## Undo an update

Revert the commit that changed the version.

## What can change

The [release notes](https://github.com/humanesky/microshopic/releases) say first whether you have to change anything. `microshopic check` also explains what to change.

Updates leave your own files alone, including those in `themes/`.
