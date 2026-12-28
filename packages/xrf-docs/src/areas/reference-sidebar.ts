import { type Dirent, readdirSync } from "node:fs";
import { join } from "node:path";

import type { DefaultTheme } from "vitepress";

/**
 * Lists the generated pages of an area for its sidebar: a collapsed group for each directory, named as it is, with a
 * link for each page.
 *
 * @param directory - Directory of the area's generated pages.
 * @param address - Address the directory is served at, with a slash at both ends.
 */
export function readReferenceSidebar(directory: string, address: string): Array<DefaultTheme.SidebarItem> {
  return listNames(directory, (entry) => entry.isDirectory()).map((group) => ({
    text: group,
    link: `${address}${group}/`,
    collapsed: true,
    items: listNames(join(directory, group), (entry) => entry.isFile())
      .filter((page) => page !== "index")
      .map((page) => ({ text: page, link: `${address}${group}/${page}` })),
  }));
}

function listNames(directory: string, isListed: (entry: Dirent) => boolean): Array<string> {
  return readdirSync(directory, { withFileTypes: true })
    .filter(isListed)
    .map((entry) => entry.name.replace(/\.md$/, ""))
    .sort();
}
