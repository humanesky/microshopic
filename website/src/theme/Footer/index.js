import Link from "@docusaurus/Link";
import styles from "./styles.module.css";

const GITHUB = "https://github.com/humanesky/microshopic";

const LINKS = [
  { label: "Get started", to: "/docs/start" },
  { label: "Questions and answers", to: "/docs/faq" },
  { label: "Demo shop", to: "https://demo.microshopic.com" },
  { label: "Source code", to: GITHUB },
  { label: "Report a problem", to: `${GITHUB}/issues` },
  { label: "npm package", to: "https://www.npmjs.com/package/microshopic" },
];

const PROJECTS = [
  { label: "Workjournal", to: "https://workjournal.pro", text: "Shared memory for your project, for people and AI agents" },
  { label: "Skillforests", to: "https://skillforests.com", text: "Skill maps that show where you stand and what to grow next" },
  { label: "Devibify", to: "https://devibify.now", text: "Fixes for vibe-coded apps, without a rewrite" },
  { label: "Mind Coding Institute", to: "https://mindcoding.institute", text: "The discipline of directing AI" },
  { label: "Venture Squad", to: "https://venturesquad.eu", text: "Helps startups get ready to scale" },
];

/** Replaces the footer of the Docusaurus theme, which can't show text next to its links. */
export default function Footer() {
  return (
    <footer className={`footer ${styles.footer}`}>
      <div className={styles.columns}>
        <section>
          <h2>About me</h2>
          <p>
            I'm Juliusz Fedyk, a Senior Engineering Manager in Tokyo. I build frontend teams and the people in them, and
            small tools like this one.
          </p>
          <ul className={styles.profiles}>
            <li>
              <Link to="https://juliuszfedyk.com">juliuszfedyk.com</Link>
            </li>
            <li>
              <Link to="https://www.linkedin.com/in/jfedyk/">LinkedIn</Link>
            </li>
          </ul>
        </section>
        <nav aria-labelledby="footer-links">
          <h2 id="footer-links">Microshopic</h2>
          <ul>
            {LINKS.map(({ label, to }) => (
              <li key={to}>
                <Link to={to}>{label}</Link>
              </li>
            ))}
          </ul>
        </nav>
        <nav aria-labelledby="footer-projects">
          <h2 id="footer-projects">My other projects</h2>
          <ul>
            {PROJECTS.map(({ label, to, text }) => (
              <li key={to}>
                <Link to={to}>{label}</Link>
                <span>{text}</span>
              </li>
            ))}
          </ul>
        </nav>
      </div>
      <p className={styles.license}>
        Open source, with the MIT license. This website counts visits with its own Umami, without cookies.
      </p>
    </footer>
  );
}
