import { themes } from "prism-react-renderer";

const github = "https://github.com/humanesky/microshopic";

/** @type {import("@docusaurus/types").Config} */
export default {
  title: "Microshopic",
  tagline: "A tiny open-source shop for Cloudflare and Stripe",
  favicon: "img/mug.svg",
  url: "https://microshopic.com",
  baseUrl: "/",
  trailingSlash: false,
  onBrokenLinks: "throw",
  onBrokenAnchors: "throw",
  // The documentation is plain Markdown that also has to work on GitHub.
  markdown: { format: "detect", hooks: { onBrokenMarkdownLinks: "throw", onBrokenMarkdownImages: "throw" } },
  presets: [
    [
      "classic",
      /** @type {import("@docusaurus/preset-classic").Options} */
      ({
        docs: {
          path: "../docs",
          sidebarPath: "./sidebars.js",
          editUrl: ({ docPath }) => `${github}/edit/main/docs/${docPath}`,
        },
        blog: false,
        theme: { customCss: "./src/css/custom.css" },
      }),
    ],
  ],
  themeConfig:
    /** @type {import("@docusaurus/preset-classic").ThemeConfig} */
    ({
      colorMode: { disableSwitch: true },
      navbar: {
        title: "Microshopic",
        logo: { alt: "", src: "img/mug.svg" },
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
          { label: "Source code", href: github },
          { label: "Report a problem", href: `${github}/issues` },
          { label: "npm package", href: "https://www.npmjs.com/package/microshopic" },
        ],
        copyright: "Open source, with the MIT license.",
      },
      prism: { theme: themes.github, additionalLanguages: ["toml"] },
    }),
};
