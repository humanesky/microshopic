#!/usr/bin/env node
// Runs the build tool for this computer.
const { spawnSync } = require("node:child_process");
const { existsSync } = require("node:fs");
const { join } = require("node:path");

// Windows on ARM runs x64 programs.
const platform = process.platform === "win32" ? "win32-x64" : `${process.platform}-${process.arch}`;
const tool = join(__dirname, "bin", `${platform}${process.platform === "win32" ? ".exe" : ""}`);

if (!existsSync(tool)) {
  console.error(`Microshopic doesn't support this computer (${process.platform}-${process.arch}).`);
  console.error("It works on Linux, macOS and Windows, with an x64 or ARM64 processor.");
  process.exit(2);
}

const { status, error } = spawnSync(tool, process.argv.slice(2), { stdio: "inherit" });
if (error) console.error(`Can't start the build tool: ${error.message}`);
process.exit(status ?? 2);
