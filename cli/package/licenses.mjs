import * as cp from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";

/**
 * Collects the third-party notices a shipped binary must carry, from what it links.
 *
 * `cargo about` covers the registry crates, with the accepted licences in `about.toml`. A workspace crate keeps the
 * credits of code it adapts in its own directory, as `THIRD_PARTY_NOTICES.md` or `LICENSE-*` files.
 */
export const REPOSITORY_ROOT = path.resolve(import.meta.dirname, "..", "..");

const RULE = "=".repeat(80);
const THIN_RULE = "-".repeat(80);
const LINE_WIDTH = 120;
/**
 * @type {Record<string, string>}
 */
const MANIFESTS = {
  "xrf-editor": "bin/xrf-editor/Cargo.toml",
  "xrf-cli": "bin/xrf-cli/Cargo.toml",
  "xrf-game": "bin/xrf-game/Cargo.toml",
};
const NOTICE_FILE = /^(THIRD_PARTY_NOTICES\.md|LICENSE-.+)$/;
// `cargo tree --format {p}` prints a workspace member with its directory, `name v0.1.0 (proc-macro) (C:\...)`, and
// marks a repeated crate `(*)`.
const LOCAL_PACKAGE = /^(\S+) v\S+(?: \(proc-macro\))? \(([A-Za-z]:\\[^)]+|\/[^)]+)\)(?: \(\*\))?$/;

/**
 * @typedef {object} BinaryGraph
 * @property {string} binary - Workspace package that builds the binary.
 * @property {Array<string>} [features] - Features the shipped build enables.
 */

/**
 * @typedef {object} CrateNotice
 * @property {string} crate - Workspace crate that keeps the file.
 * @property {string} file - The file's path.
 * @property {string} name - Name it ships under: the crate's name, then the file's, with `.txt` added to a bare
 *   `LICENSE-*`.
 */

/**
 * Renders the licences of the registry crates a binary links, grouped by licence text.
 *
 * @param {BinaryGraph} graph - The binary and its features.
 * @returns {string} The notices.
 */
export function renderCrateLicenses({ binary, features = [] }) {
  // Written to a file, since cargo-about refuses to write to a pipe under PowerShell, the CI shell on Windows.
  const output = path.join(REPOSITORY_ROOT, "target", "licenses", `${binary}-crates.json`);

  fs.mkdirSync(path.dirname(output), { recursive: true });
  cp.execFileSync(
    "cargo",
    [
      "about",
      "generate",
      "--format",
      "json",
      "--locked",
      "--fail",
      "--manifest-path",
      getManifest(binary),
      "--target",
      getHostTarget(),
      "--output-file",
      output,
      ...(features.length > 0 ? ["--features", features.join(" ")] : []),
    ],
    { cwd: REPOSITORY_ROOT, stdio: ["ignore", "inherit", "inherit"] }
  );

  const report = JSON.parse(readText(output));

  const sections = report.licenses.map((license) => {
    const crates = license.used_by.map((it) => `${it.crate.name} ${it.crate.version}`).join(", ");

    return [RULE, license.name, ...wrap(`Used by: ${crates}`), THIN_RULE, license.text.trim(), ""].join("\n");
  });

  return [`Third-party crates linked into ${binary}, grouped by the licence each is used under.`, "", ...sections].join(
    "\n"
  );
}

/**
 * Lists the credits that the linked workspace crates keep for code they adapt.
 *
 * @param {BinaryGraph} graph - The binary and its features.
 * @returns {Array<CrateNotice>} The credits, ordered by crate, then by file.
 */
export function findCrateNotices({ binary, features = [] }) {
  const tree = cp.execFileSync(
    "cargo",
    [
      "tree",
      "--locked",
      "--package",
      binary,
      "--edges",
      "normal",
      "--target",
      getHostTarget(),
      "--prefix",
      "none",
      "--format",
      "{p}",
      ...(features.length > 0 ? ["--features", features.join(",")] : []),
    ],
    { cwd: REPOSITORY_ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] }
  );

  /**
   * @type {Map<string, string>}
   */
  const members = new Map();

  for (const line of tree.split(/\r?\n/)) {
    const match = LOCAL_PACKAGE.exec(line.trim());

    if (match) {
      members.set(match[1], match[2]);
    }
  }

  return [...members]
    .sort(([left], [right]) => left.localeCompare(right))
    .flatMap(([crate, directory]) =>
      fs
        .readdirSync(directory)
        .filter((file) => NOTICE_FILE.test(file))
        .sort()
        .map((file) => ({
          crate,
          file: path.join(directory, file),
          name: `${crate}-${path.extname(file) ? file : `${file}.txt`}`,
        }))
    );
}

/**
 * Renders the licence files of every npm package in the UI bundle.
 *
 * @param {string} file - JSON file the UI build writes beside its bundle
 *   (`packages/xrf-editor-ui/cli/build/licenses.ts`).
 * @returns {string} The notices.
 */
export function renderNpmLicenses(file) {
  if (!fs.existsSync(file)) {
    throw new Error(`'${path.relative(REPOSITORY_ROOT, file)}' is missing: build the user interface first`);
  }

  /**
   * @type {Array<{ name: string, version: string, license: string, files: Array<{ name: string, text: string }> }>}
   */
  const packages = JSON.parse(readText(file));

  const sections = packages.map((it) =>
    [
      RULE,
      `${it.name} ${it.version} (${it.license})`,
      ...it.files.flatMap((licence) => [THIN_RULE, licence.text.trim()]),
      "",
    ].join("\n")
  );

  return ["Third-party npm packages bundled into the xrf-editor user interface.", "", ...sections].join("\n");
}

/**
 * Writes a binary's notices into an install's `licenses/`: the repository's licence, the registry crates' licences and
 * the workspace crates' credits.
 *
 * Each file is named for what it covers, so archives extracted into one install do not overwrite each other's files.
 *
 * @param {string} licenses - The install's `licenses/` directory.
 * @param {BinaryGraph} graph - The binary and its features.
 */
export function writeBinaryLicenses(licenses, graph) {
  fs.mkdirSync(licenses, { recursive: true });
  fs.copyFileSync(path.join(REPOSITORY_ROOT, "LICENSE"), path.join(licenses, "xrf-LICENSE.txt"));
  writeText(path.join(licenses, `${graph.binary}-rust-crates.txt`), renderCrateLicenses(graph));

  for (const notice of findCrateNotices(graph)) {
    fs.copyFileSync(notice.file, path.join(licenses, notice.name));
  }
}

/**
 * Writes a text file with LF line endings, creating its directory.
 *
 * @param {string} file - The file's path.
 * @param {string} text - The file's contents.
 */
export function writeText(file, text) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text.replace(/\r\n/g, "\n"));
}

/**
 * @param {string} file - A text file.
 * @returns {string} The file's contents, without a byte-order mark.
 */
function readText(file) {
  return fs.readFileSync(file, "utf8").replace(/^\uFEFF/, "");
}

/**
 * @param {string} binary - Workspace package that builds a shipped binary.
 * @returns {string} The path of its manifest.
 */
function getManifest(binary) {
  const manifest = MANIFESTS[binary];

  if (!manifest) {
    throw new Error(`No shipped binary is called '${binary}'`);
  }

  return path.join(REPOSITORY_ROOT, manifest);
}

/**
 * @type {string | null}
 */
let hostTarget = null;

/**
 * @returns {string} The toolchain's host target triple, which the binary is built for.
 */
function getHostTarget() {
  if (hostTarget === null) {
    const host = cp
      .execFileSync("rustc", ["-vV"], { cwd: REPOSITORY_ROOT, encoding: "utf8" })
      .split(/\r?\n/)
      .find((line) => line.startsWith("host: "));

    if (!host) {
      throw new Error("'rustc -vV' named no host target");
    }

    hostTarget = host.slice("host: ".length).trim();
  }

  return hostTarget;
}

/**
 * @param {string} text - One line of prose.
 * @returns {Array<string>} The text broken at spaces into lines no wider than the notices.
 */
function wrap(text) {
  /**
   * @type {Array<string>}
   */
  const lines = [];
  let line = "";

  for (const word of text.split(" ")) {
    if (line && line.length + 1 + word.length > LINE_WIDTH) {
      lines.push(line);
      line = word;
    } else {
      line = line ? `${line} ${word}` : word;
    }
  }

  return line ? [...lines, line] : lines;
}
