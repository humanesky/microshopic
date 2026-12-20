# Find and fix mistakes

A mistake in a file never breaks your live shop. The build stops, the shop stays as it was, and the error names the file and the line, and explains how to fix it:

```text
products/blue-mug/product.md, line 3
  The price must be in quotes
  Write it like this: price = "24.00"
```

The check doesn't stop at the first problem, so you can usually fix everything in one go. Sometimes a fix makes it possible to check more, and another problem shows up.

## Where to find the errors

In Cloudflare, open your Worker, then **Deployments**, and open the build that failed. The errors are in its log.

Some things are only **warnings**, such as a theme with text that's hard to read. They are in the same place, but the shop is still updated.

## On your own computer

You need Node.js 22 or later. Run `npm install` once in your shop's folder, and then:

```sh
npx microshopic check
```

`build` does the same check, then writes the website to the `.microshopic/site` folder:

```sh
npx microshopic build
```

If the check finds a problem, the earlier build is removed, so it can't be deployed by mistake.

## On GitHub Actions

`microshopic check` also shows the problems on the lines they refer to. The template has a [workflow](https://github.com/humanesky/microshopic/blob/main/template/.github/workflows/check.yml) for this. The deploy button can't copy it, so add it to your repo yourself if you want it.
