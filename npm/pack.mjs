// Makes the npm package from the files that the release workflow built:
// bin/<platform>-<arch> and worker/.
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const folder = import.meta.dirname;
const tools = ["linux-x64", "linux-arm64", "darwin-x64", "darwin-arm64", "win32-x64.exe"];
const files = [...tools.map((tool) => `bin/${tool}`), "worker/index.js", "worker/index_bg.wasm"];
const missing = files.filter((file) => !existsSync(join(folder, file)));
if (missing.length > 0) {
  console.error(`Missing in the npm folder: ${missing.join(", ")}`);
  process.exit(1);
}
// Downloaded build results lose their permissions.
for (const tool of tools) chmodSync(join(folder, "bin", tool), 0o755);

copyFileSync(join(folder, "../LICENSE"), join(folder, "LICENSE"));
writeFileSync(join(folder, "THIRD-PARTY-LICENSES.txt"), thirdPartyLicenses());
execFileSync("npm", ["pack"], { cwd: folder, stdio: "inherit" });

function thirdPartyLicenses() {
  const metadata = execFileSync("cargo", ["metadata", "--format-version", "1", "--locked"], {
    cwd: folder,
    maxBuffer: 1e9,
  });
  // Many libraries have exactly the same license text.
  const users = new Map();
  for (const library of JSON.parse(metadata).packages) {
    if (!library.source) continue; // Ours.
    const source = dirname(library.manifest_path);
    const texts = readdirSync(source, { withFileTypes: true })
      .filter((file) => file.isFile() && /^(licen[sc]e|copying|notice|unlicense)/i.test(file.name))
      .map((file) => readFileSync(join(source, file.name), "utf8").replaceAll("\r\n", "\n").trim());
    const name = `${library.name} ${library.version} (${library.license}) ${library.repository ?? ""}`;
    for (const text of texts.length > 0 ? texts : [`License: ${library.license}`]) {
      users.set(text, [...(users.get(text) ?? []), name.trim()]);
    }
  }
  const parts = [...users].map(([text, names]) => `${names.join("\n")}\n\n${text}`);
  return `Microshopic contains these libraries.\n\n${parts.join(`\n\n${"=".repeat(80)}\n\n`)}\n`;
}
