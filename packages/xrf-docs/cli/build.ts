/**
 * Builds the site, fails on links that lead nowhere, and writes the search index into it.
 *
 * `--allow-lfs-pointers` accepts images and videos not fetched from Git LFS, for a build that is only checked.
 */
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";

import { build, resolveConfig } from "vitepress";

import { writeSearchIndex } from "#/search/search-index";
import { type ISearchRecord, readSearchRecords } from "#/search/search-record";
import { findUnreachableRecords } from "#/search/unreachable-records";
import { findBrokenLinks } from "#/site/broken-links";
import { findLfsPointers } from "#/site/lfs-pointers";
import { type ISite, readSite } from "#/site/site-page";

const ROOT: string = resolve(import.meta.dirname, "..");

const { values: options } = parseArgs({ options: { "allow-lfs-pointers": { type: "boolean", default: false } } });

await build(ROOT);

const { outDir, site: siteData } = await resolveConfig(ROOT, "build", "production");
const site: ISite = await readSite(resolve(outDir));

failOnAny(
  "Broken links",
  findBrokenLinks(site, siteData.base).map(({ href, page, reason }) => `/${page} -> ${href}: ${reason}`)
);

if (!options["allow-lfs-pointers"]) {
  failOnAny("Files not fetched from Git LFS, run `git lfs pull`", await findLfsPointers(outDir, site.files));
}

const records: Array<ISearchRecord> = site.pages.flatMap(readSearchRecords);

await writeSearchIndex({ base: siteData.base, outputPath: join(outDir, "pagefind"), records });

failOnAny(
  "Entries that search does not find by their name",
  (await findUnreachableRecords({ base: siteData.base, records, siteDirectory: outDir })).map(
    ({ parents, path, title }) => `/${path}: ${[...parents, title].join(" › ")}`
  )
);

console.info(`Built ${site.pages.length} pages and ${records.length} search entries into ${outDir}`);

/**
 * Prints `problems` under a title and ends the build when there is one.
 */
function failOnAny(title: string, problems: Array<string>): void {
  if (problems.length) {
    console.error([`${title} (${problems.length}):`, ...problems.map((problem) => `  ${problem}`)].join("\n"));
    process.exit(1);
  }
}
