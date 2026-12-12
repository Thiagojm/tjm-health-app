// Builds the validator (crate hr-core, binary hr-validate) in release mode
// and copies it to src-tauri/binaries/ under the name Tauri expects for a
// sidecar: hr-validate-sidecar-<target triple>[.exe].

import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const app = join(dirname(fileURLToPath(import.meta.url)), "..");
const root = join(app, "..");
const host = execFileSync("rustc", ["-vV"], { encoding: "utf8" }).match(/^host: (\S+)/m)[1];
const triple = process.env.TAURI_ENV_TARGET_TRIPLE || host;
const ext = triple.includes("windows") ? ".exe" : "";

const args = ["build", "--release", "-p", "hr-core", "--bin", "hr-validate"];
if (triple !== host) args.push("--target", triple);
execFileSync("cargo", args, { cwd: root, stdio: "inherit" });

const built = join(root, "target", ...(triple !== host ? [triple] : []), "release", `hr-validate${ext}`);
const dest = join(app, "src-tauri", "binaries", `hr-validate-sidecar-${triple}${ext}`);
mkdirSync(dirname(dest), { recursive: true });
copyFileSync(built, dest);
console.log(`sidecar: ${dest}`);
