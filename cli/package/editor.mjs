import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

import { packArchive, parsePackageArguments, requireNoLfsPointers } from "./archive.mjs";
import { findCrateNotices, renderCrateLicenses, renderNpmLicenses, REPOSITORY_ROOT, writeText } from "./licenses.mjs";

/**
 * Packs a built desktop application into the archive it ships as. The archive holds one `xrf-editor/` folder with the
 * executable, the renderer resources beside it (the shader compiler, lookup textures and, in DLSS builds, NVIDIA's runtime
 * and licence), the repository licence, and `licenses/` with the notices of everything compiled into the executable:
 * the Rust crates, the npm packages of the embedded page, and the credits workspace crates keep for code they adapt.
 * A bundled library's own licence stays beside it in `resources/`.
 *
 * Usage: node cli/package/editor.mjs [--profile release] --name xrf-editor-windows-x64
 * Writes `target/package/<name>.zip`.
 */
const EXECUTABLE = "xrf-editor.exe";

if (process.platform !== "win32") {
  throw new Error("The desktop application is packaged on Windows only");
}

const { profile, name } = parsePackageArguments();
const built = path.join(REPOSITORY_ROOT, "target", profile);
const executable = path.join(built, EXECUTABLE);
const resources = path.join(built, "resources");

for (const required of [executable, path.join(resources, "renderer")]) {
  if (!fs.existsSync(required)) {
    throw new Error(`'${path.relative(REPOSITORY_ROOT, required)}' is missing: build the application first`);
  }
}

requireNoLfsPointers(resources);

const isDlss = fs.existsSync(path.join(resources, "renderer", "dlss"));
// The page's packages, as the release UI build recorded them beside its bundle.
const npmPackages = path.join(REPOSITORY_ROOT, "packages", "xrf-editor-ui", "target", "licenses", "npm-packages.json");
const graph = { binary: "xrf-editor", features: isDlss ? ["dlss"] : [] };

console.info(`Packing xrf-editor ${isDlss ? "with" : "without"} DLSS`);

packArchive(name, "xrf-editor", (folder) => {
  const licenses = path.join(folder, "licenses");

  fs.copyFileSync(executable, path.join(folder, EXECUTABLE));
  fs.cpSync(resources, path.join(folder, "resources"), { recursive: true });
  fs.copyFileSync(path.join(REPOSITORY_ROOT, "LICENSE"), path.join(folder, "LICENSE"));
  writeText(path.join(licenses, "rust-crates.txt"), renderCrateLicenses(graph));
  writeText(path.join(licenses, "npm-packages.txt"), renderNpmLicenses(npmPackages));

  for (const notice of findCrateNotices(graph)) {
    fs.copyFileSync(notice.file, path.join(licenses, notice.name));
  }
});
