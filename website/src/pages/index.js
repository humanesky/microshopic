import Head from "@docusaurus/Head";
import Link from "@docusaurus/Link";
import Layout from "@theme/Layout";
import TryIt from "../components/TryIt";
import defaultTheme from "../../../docs/images/theme-default.png";
import nightTheme from "../../../docs/images/theme-night.png";
import paperTheme from "../../../docs/images/theme-paper.png";
import styles from "./index.module.css";

const DEPLOY =
  "https://deploy.workers.cloudflare.com/?url=https://github.com/humanesky/microshopic/tree/main/template";

const DESCRIPTION =
  "Microshopic is a free, open-source and very simple shop for up to 20 products, without a stock count. Your products are text files in a Git repo, Cloudflare hosts the shop, and Stripe takes the payments.";

// Describes Microshopic to search engines, with facts that are also on the page.
const STRUCTURED_DATA = {
  "@context": "https://schema.org",
  "@graph": [
    { "@type": "WebSite", name: "Microshopic", url: "https://microshopic.com/" },
    {
      "@type": "SoftwareApplication",
      name: "Microshopic",
      url: "https://microshopic.com/",
      description: DESCRIPTION,
      applicationCategory: "BusinessApplication",
      operatingSystem: "Any",
      isAccessibleForFree: true,
      license: "https://opensource.org/license/mit",
      offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
      author: {
        "@type": "Person",
        name: "Juliusz Fedyk",
        url: "https://juliuszfedyk.com",
        sameAs: ["https://www.linkedin.com/in/jfedyk/"],
      },
      sameAs: ["https://github.com/humanesky/microshopic", "https://www.npmjs.com/package/microshopic"],
    },
  ],
};

const LOOKS = [
  { name: "default", image: defaultTheme, text: "Plain white, with the customer's own system font." },
  { name: "paper", image: paperTheme, text: "Warm paper, serif letters and square corners." },
  { name: "night", image: nightTheme, text: "Dark, with amber buttons and round corners." },
];

export default function Home() {
  return (
    <Layout description={DESCRIPTION}>
      <Head>
        <title>Microshopic: open-source shop for Cloudflare and Stripe</title>
        <meta property="og:title" content="Microshopic: open-source shop for Cloudflare and Stripe" />
        <script type="application/ld+json">{JSON.stringify(STRUCTURED_DATA)}</script>
      </Head>
      <main className={styles.home}>
        <header className={styles.hero}>
          <div className={styles.intro}>
            <h1>A whole shop in one small folder</h1>
            <div>
              <p>
                Microshopic is a free, open-source shop for selling a few things, and as simple as it gets: up to 20
                products, no stock count. Each product is a text file with pictures next to it. Cloudflare hosts the
                shop, and Stripe takes the payments.
              </p>
              <p className={styles.actions}>
                <Link className={styles.deploy} to={DEPLOY}>Deploy to Cloudflare</Link>
                <Link to="https://demo.microshopic.com">Visit the demo shop</Link>
                <Link to="/docs/start">Get started</Link>
              </p>
            </div>
          </div>
          <TryIt />
        </header>

        <p className={styles.status}>
          <strong>Microshopic is in early development.</strong> You can sell with a live Stripe key, but at your own
          risk: we take no responsibility for problems or losses. Checkout is tested in Stripe's test mode, but not yet
          with real payments, so place an order yourself first.
        </p>

        <section className={styles.looks}>
          <h2>Pick a look, or make your own</h2>
          <p>
            A look is one file with colors, fonts, spacing and corners. New shops have three, and a fourth to start your
            own from. You can also give <Link to="/docs/themes">the theme guide</Link> to an AI assistant and describe
            what you want.
          </p>
          <ul>
            {LOOKS.map(({ name, image, text }) => (
              <li key={name}>
                <img src={image} alt={`A shop page in the ${name} look`} width="900" height="425" loading="lazy" />
                <h3>{name}</h3>
                <p>{text}</p>
              </li>
            ))}
          </ul>
        </section>

        <section className={styles.facts}>
          <div>
            <h2>What it does</h2>
            <ul>
              <li>Makes a website from your files, with a gallery for each product</li>
              <li>Keeps a cart, and sends customers to Stripe's payment page</li>
              <li>Charges one shipping price per country</li>
              <li>Lets Stripe calculate tax, if you turn it on there</li>
              <li>Explains mistakes in plain words, and keeps the live shop as it was until they're fixed</li>
            </ul>
          </div>
          <div>
            <h2>What it leaves out</h2>
            <ul>
              <li>Stock counts. A purchase doesn't change the shop, so don't sell one-off items with it</li>
              <li>Customer accounts</li>
              <li>An admin page. You edit files, for example on GitHub's website</li>
              <li>Order lists. They are in your Stripe account</li>
              <li>More than 20 products</li>
            </ul>
            <p>
              The <Link to="/docs/faq">questions and answers</Link> explain what a shop costs, and when you should use
              Shopify or WooCommerce instead.
            </p>
          </div>
        </section>
      </main>
    </Layout>
  );
}
