import { readdirSync } from "node:fs";
import { join } from "node:path";

import type { DefaultTheme } from "vitepress";

import type { ISidebarItem } from "#/areas/area";

/**
 * Returns a sidebar with the generated pages listed in every item that asks for them.
 *
 * @param sidebar - Sidebar of an area.
 * @param root - Directory of all generated pages.
 */
export function createSidebar(sidebar: ReadonlyArray<ISidebarItem>, root: string): Array<DefaultTheme.SidebarItem> {
  return sidebar.map(({ generated, items, ...item }) => {
    if (!items && !generated) {
      return item;
    }

    return {
      ...item,
      items: [
        ...createSidebar(items ?? [], root),
        ...(generated ? listPages(join(root, generated.directory), `/${generated.directory}/`, generated.omit) : []),
      ],
    };
  });
}

/**
 * Lists a link for each page of a directory and a collapsed group for each directory in it, both named as they are.
 */
function listPages(directory: string, address: string, omit: Array<string> = []): Array<DefaultTheme.SidebarItem> {
  return readdirSync(directory, { withFileTypes: true })
    .map((entry) => ({ name: entry.name.replace(/\.md$/, ""), isDirectory: entry.isDirectory() }))
    .filter(({ name }) => name !== "index" && !omit.includes(name))
    .sort((first, second) => (first.name < second.name ? -1 : 1))
    .map(({ isDirectory, name }) =>
      isDirectory
        ? {
            text: name,
            link: `${address}${name}/`,
            collapsed: true,
            items: listPages(join(directory, name), `${address}${name}/`),
          }
        : { text: name, link: `${address}${name}` }
    );
}
