import path from "node:path";
import { themes } from "prism-react-renderer";
import aiFiles from "./ai-files.js";
import { SEO } from "./seo.js";

const github = "https://github.com/humanesky/microshopic";

/** Adds the title and description for search engines to a page in docs. */
async function parseFrontMatter(params) {
  const result = await params.defaultParseFrontMatter(params);
  const id = path.basename(params.filePath, ".md");
  if (path.basename(path.dirname(params.filePath)) !== "docs") return result;
  if (!SEO[id]) throw new Error(`Add a title and a description for ${id} to website/seo.js`);
  const heading = params.fileContent.match(/^# (.+)$/m)[1];
  return { ...result, frontMatter: { ...result.frontMatter, ...SEO[id], sidebar_label: heading } };
}

/** @type {import("@docusaurus/types").Config} */
export default {
  title: "Microshopic",
  tagline: "A tiny open-source shop for Cloudflare and Stripe",
  favicon: "img/icon.svg",
  url: "https://microshopic.com",
  // For home screens, where the icon needs a background.
  headTags: [{ tagName: "link", attributes: { rel: "apple-touch-icon", href: "/img/icon-180.png" } }],
  baseUrl: "/",
  trailingSlash: false,
  onBrokenLinks: "throw",
  onBrokenAnchors: "throw",
  // The documentation is plain Markdown that also has to work on GitHub.
  markdown: {
    format: "detect",
    parseFrontMatter,
    hooks: { onBrokenMarkdownLinks: "throw", onBrokenMarkdownImages: "throw" },
  },
  plugins: [aiFiles],
  presets: [
    [
      "classic",
      /** @type {import("@docusaurus/preset-classic").Options} */
      ({
        docs: {
          path: "../docs",
          sidebarPath: "./sidebars.js",
          showLastUpdateTime: true,
          editUrl: ({ docPath }) => `${github}/edit/main/docs/${docPath}`,
        },
        blog: false,
        sitemap: { lastmod: "date", changefreq: null, priority: null },
        theme: { customCss: "./src/css/custom.css" },
      }),
    ],
  ],
  themeConfig:
    /** @type {import("@docusaurus/preset-classic").ThemeConfig} */
    ({
      // For link previews. Made from social.html.
      image: "img/social.png",
      colorMode: { disableSwitch: true },
      navbar: {
        logo: { alt: "Microshopic", src: "img/logotype.svg", width: 190, height: 34 },
        items: [
          { to: "/docs/start", label: "Documentation", position: "right" },
          { href: "https://demo.microshopic.com", label: "Demo shop", position: "right" },
          { href: `${github}/releases`, label: "Releases", position: "right" },
          { href: github, label: "GitHub", position: "right" },
        ],
      },
      footer: {
        links: [
          { label: "Get started", to: "/docs/start" },
          { label: "Questions and answers", to: "/docs/faq" },
          { label: "Source code", href: github },
          { label: "Report a problem", href: `${github}/issues` },
          { label: "npm package", href: "https://www.npmjs.com/package/microshopic" },
        ],
        copyright: "Open source, with the MIT license.",
      },
      prism: { theme: themes.github, additionalLanguages: ["toml"] },
    }),
};
