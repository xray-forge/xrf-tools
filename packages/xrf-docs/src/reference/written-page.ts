import { existsSync } from "node:fs";
import { relative, resolve } from "node:path";

import type { IReferencePage } from "#/reference/reference-page";

/**
 * Stands in a page written by hand where the generated part of its address goes.
 */
export const REFERENCE_MARK: string = "<!-- @reference -->";

/**
 * Directory of the pages written by hand, in the site's package.
 */
const PAGES: string = "pages";

/**
 * Returns whether a page written by hand has an address, and so holds the generated page of it.
 *
 * @param root - Directory of the site's package.
 * @param path - Address of the page.
 */
export function isWrittenPage(root: string, path: string): boolean {
  return existsSync(resolve(root, PAGES, `${path}.md`));
}

/**
 * Puts the generated part of an address into the page written by hand for it.
 *
 * @param path - Address of the page.
 * @param source - Markdown of the page written by hand.
 * @param content - Generated part, if the reference has a page of the address.
 * @throws {Error} If the page leaves the generated part out, or asks for one that does not exist.
 */
export function insertReference(path: string, source: string, content: string | undefined): string {
  const parts: Array<string> = source.split(REFERENCE_MARK);

  if (content === undefined && parts.length > 1) {
    throw new Error(`pages/${path}.md has ${REFERENCE_MARK}, but the reference has no page of its address`);
  }

  if (content !== undefined && parts.length !== 2) {
    throw new Error(`pages/${path}.md stands for a page of the reference: write ${REFERENCE_MARK} once, where it goes`);
  }

  return parts.join(content);
}

/**
 * Creates the Vite plugin that completes the pages written by hand with their generated parts.
 *
 * @param root - Directory of the site's package.
 * @param pages - Every page of the reference.
 */
export function createWrittenPagePlugin(root: string, pages: ReadonlyArray<IReferencePage>) {
  const contents: Map<string, string> = new Map(pages.map(({ content, path }) => [path, content]));

  return {
    name: "xrf-written-page",
    // Before VitePress compiles the page.
    enforce: "pre" as const,
    transform(source: string, id: string): string | undefined {
      const file: string = relative(resolve(root, PAGES), id).replaceAll("\\", "/");

      if (file.startsWith("..") || !file.endsWith(".md")) {
        return undefined;
      }

      const path: string = file.slice(0, -".md".length);

      return insertReference(path, source, contents.get(path));
    },
  };
}
