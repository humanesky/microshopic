import { cp, mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { SEO } from "./seo.js";
import sidebars from "./sidebars.js";

// Adds the documentation as plain Markdown, which AI assistants read more easily than a website:
// /docs/<page>.md for each page, all of them in /llms-full.txt, and an overview in /llms.txt
// (https://llmstxt.org). They have the same text as the pages.
export default function aiFiles({ siteDir, siteConfig: { url } }) {
  const docs = path.join(siteDir, "../docs");
  return {
    name: "ai-files",
    async postBuild({ outDir }) {
      const groups = [{ label: "Start", items: [] }];
      for (const item of sidebars.docs) {
        if (typeof item === "string") groups[0].items.push(item);
        else groups.push(item);
      }
      const ids = groups.flatMap(({ items }) => items);
      const files = (await readdir(docs)).filter((file) => file.endsWith(".md")).map((file) => file.slice(0, -3));
      const missing = files.filter((id) => !ids.includes(id));
      if (missing.length > 0) throw new Error(`Add these pages to sidebars.js: ${missing.join(", ")}`);

      await mkdir(path.join(outDir, "docs"), { recursive: true });
      await cp(path.join(docs, "images"), path.join(outDir, "docs/images"), { recursive: true });
      const pages = {};
      for (const id of ids) {
        const text = await readFile(path.join(docs, `${id}.md`), "utf8");
        // Links also have to work when the text is read somewhere else.
        pages[id] = text
          .replace(/\]\(([a-z-]+)\.md(#[^)]*)?\)/g, (_, page, anchor = "") => `](${url}/docs/${page}${anchor})`)
          .replace(/\]\(images\//g, `](${url}/docs/images/`);
        await writeFile(path.join(outDir, `docs/${id}.md`), pages[id]);
      }

      const titles = Object.fromEntries(ids.map((id) => [id, pages[id].match(/^# (.+)$/m)[1]]));
      const list = groups.map(({ label, items }) => {
        const links = items.map((id) => `- [${titles[id]}](${url}/docs/${id}.md): ${SEO[id].description}`);
        return `## ${label}\n\n${links.join("\n")}`;
      });
      const overview = `# Microshopic

> Microshopic is a free, open-source and very simple shop (MIT license) for people who sell a few things, up to 20 products. Products are Markdown files in a Git repo, Cloudflare Workers hosts the static website, and customers pay with Stripe Checkout.

- There is no server, database or admin page. Orders and payments are in the owner's Stripe account.
- It has no stock count: a purchase doesn't change the shop, and a product sells until the owner marks it as sold. So it isn't suitable for one-off items. It also has no customer accounts, product variants, discount codes, downloads or subscriptions.
- It only replaces Shopify or WooCommerce for a very small shop that needs none of these.
- It's in early development. Checkout is tested in Stripe's test mode, but not yet with real payments. Owners can sell with a live Stripe key, at their own risk and without any warranty.
- To write or fix a shop's files, follow the pages below exactly: unknown settings stop the build.
`;
      const more = `## More

- [Demo shop](https://demo.microshopic.com): a finished shop with test payments
- [Source code](https://github.com/humanesky/microshopic): the build tool, the Worker and the template for new shops
- [Release notes](https://github.com/humanesky/microshopic/releases)
- [All pages in one file](${url}/llms-full.txt)
`;
      await writeFile(path.join(outDir, "llms.txt"), [overview, ...list, more].join("\n").replace(/(\S)\n## /g, "$1\n\n## "));
      const all = ids.map((id) => `<!-- ${url}/docs/${id} -->\n\n${pages[id].trim()}\n`);
      await writeFile(path.join(outDir, "llms-full.txt"), [overview, ...all].join("\n"));
    },
  };
}
