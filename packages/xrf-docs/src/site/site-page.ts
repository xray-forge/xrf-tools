import { readdir, readFile } from "node:fs/promises";
import { join, relative } from "node:path";

import { type HTMLElement, parse } from "node-html-parser";

/**
 * Built page of the site.
 */
export interface ISitePage {
  /** Address within the site, without a leading slash or extension, such as `cli/` or `cli/level/build`. */
  path: string;
  document: HTMLElement;
}

/**
 * Files of the built site.
 */
export interface ISite {
  pages: Array<ISitePage>;
  /** Paths of every file from the site's root, with forward slashes. */
  files: Set<string>;
}

/**
 * Creates a page from the HTML file built for it.
 *
 * @param file - Path of the file from the site's root, with forward slashes.
 * @param html - Contents of the file.
 */
export function createSitePage(file: string, html: string): ISitePage {
  return {
    path: file.replace(/\.html$/, "").replace(/(^|\/)index$/, "$1"),
    // The parser keeps the contents of `<pre>` as raw markup unless its list of raw elements leaves it out.
    document: parse(html, { blockTextElements: { script: true, style: true } }),
  };
}

/**
 * Reads the built site in `directory`.
 */
export async function readSite(directory: string): Promise<ISite> {
  const entries = await readdir(directory, { recursive: true, withFileTypes: true });

  const files: Array<string> = entries
    .filter((entry) => entry.isFile())
    .map((entry) => relative(directory, join(entry.parentPath, entry.name)).replaceAll("\\", "/"))
    .sort();

  const pages: Array<ISitePage> = await Promise.all(
    files
      .filter((file) => file.endsWith(".html"))
      .map(async (file) => createSitePage(file, await readFile(join(directory, file), "utf8")))
  );

  return { files: new Set(files), pages };
}
