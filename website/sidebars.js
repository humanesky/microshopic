/** @type {import("@docusaurus/plugin-content-docs").SidebarsConfig} */
export default {
  docs: [
    "start",
    { type: "category", label: "Your shop", collapsible: false, items: ["products", "pages", "settings", "themes"] },
    { type: "category", label: "Selling", collapsible: false, items: ["checkout", "tax"] },
    { type: "category", label: "Running it", collapsible: false, items: ["domain", "embed", "updates", "check"] },
    "how-it-works",
    "faq",
  ],
};
