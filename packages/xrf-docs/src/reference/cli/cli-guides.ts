import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

/**
 * Guide of the CLI, written by hand.
 */
export interface ICliGuide {
  /** File name without its extension, such as `open-archives`. */
  name: string;
  title: string;
  /** Markdown of the guide. */
  source: string;
}

/**
 * Directory of the CLI's pages written by hand, in the site's package.
 */
const CLI_PAGES: string = "pages/cli";

/**
 * Reads the guides that a command group's own page links, in its order.
 *
 * @param root - Directory of the site's package.
 * @param slug - Name of the group, such as `archive`.
 */
export function readGroupGuides(root: string, slug: string): Array<ICliGuide> {
  const page: string = resolve(root, CLI_PAGES, slug, "index.md");

  if (!existsSync(page)) {
    return [];
  }

  return [...readFileSync(page, "utf8").matchAll(/\/cli\/guides\/([\w-]+)/g)].map(([, name]) => {
    const source: string = readFileSync(resolve(root, CLI_PAGES, "guides", `${name}.md`), "utf8");

    return { name, title: /^# (.*)$/m.exec(source)?.[1] ?? name, source };
  });
}

/**
 * Finds the guides that show a command in use.
 *
 * @param guides - Guides of the command's group.
 * @param command - Command as typed, such as `xrf-cli archive pack`.
 */
export function findCommandGuides(guides: ReadonlyArray<ICliGuide>, command: string): Array<ICliGuide> {
  // The name of one command can start another's, as `pack` does `pack-patch`.
  const pattern: RegExp = new RegExp(`${command}(?![\\w-])`);

  return guides.filter(({ source }) => pattern.test(source));
}
