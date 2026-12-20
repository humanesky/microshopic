// What search engines and link previews show for each page in docs. It isn't in the pages, because
// they are plain Markdown for GitHub. The build fails if a page is missing here.
export const SEO = {
  start: {
    title: "Create a small online shop with Cloudflare and Stripe",
    description:
      "Set up an open-source shop in three steps: deploy it to Cloudflare, enter your Stripe key, and replace the example products. You don't have to install anything.",
  },
  products: {
    title: "Add products and pictures to your shop",
    description:
      "Each product is a Markdown file with a name and a price, and pictures next to it. How to add, sort, hide and mark products as sold.",
  },
  pages: {
    title: "Add pages such as About, Privacy and Terms",
    description: "Every Markdown file in the pages folder becomes a page of your shop, with a link in the menu.",
  },
  settings: {
    title: "Shop name, logo, currency and shipping prices",
    description:
      "One file, shop.toml, holds the name, logo options, homepage link and currency of your shop, and a shipping price for each country.",
  },
  themes: {
    title: "Change your shop's colors and fonts with a theme",
    description:
      "A theme is one design tokens file with colors, fonts, spacing and corners. Choose one of three, or write your own, for example with an AI assistant.",
  },
  checkout: {
    title: "Stripe Checkout for a static shop: cart, keys and orders",
    description:
      "How the cart and Stripe Checkout work together, which Stripe key you need, and how to change from test payments to real ones.",
  },
  tax: {
    title: "Sales tax and VAT with Stripe Tax",
    description: "Show prices with tax included, or let Stripe Tax add sales tax or VAT at checkout, based on the customer's address.",
  },
  domain: {
    title: "Use your own domain for your shop",
    description: "Give your shop an address such as shop.example.com. Cloudflare sets up the DNS record and the certificate.",
  },
  embed: {
    title: "Embed your shop in another website",
    description: "Show your shop, or a single product, in a frame on your blog or website. Add ?embed=true to the address and copy the code.",
  },
  updates: {
    title: "Update your shop to a new version",
    description: "Your shop changes only when you choose to update. How to get new versions of Microshopic with Dependabot, Renovate or npm.",
  },
  check: {
    title: "Find and fix mistakes in your shop's files",
    description: "If a file isn't written correctly, the build stops and your live shop stays as it was. How to find the error, and which mistakes it can't notice.",
  },
  "how-it-works": {
    title: "How a static shop works with Cloudflare Workers and Stripe",
    description:
      "How Microshopic turns Markdown files into a static shop, takes prices from the repo at checkout, and leaves orders and payments to Stripe.",
  },
  faq: {
    title: "Compared with Shopify and WooCommerce, costs and limits",
    description:
      "Microshopic is for very small shops and has no stock count. How it compares with Shopify and WooCommerce, what it costs, and how safe it is.",
  },
};
