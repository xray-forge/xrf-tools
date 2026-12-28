import type { DefaultTheme } from "vitepress";

import type { ISidebarItem } from "#/areas/area";

/**
 * Returns a sidebar with the reference pages listed in every item that asks for them.
 *
 * @param sidebar - Sidebar of an area.
 * @param pages - Addresses of all reference pages, such as `cli/level/build`.
 */
export function createSidebar(
  sidebar: ReadonlyArray<ISidebarItem>,
  pages: ReadonlyArray<string>
): Array<DefaultTheme.SidebarItem> {
  return sidebar.map(({ items, reference, ...item }) => {
    if (!items && !reference) {
      return item;
    }

    return {
      ...item,
      items: [
        ...createSidebar(items ?? [], pages),
        ...(reference ? listPages(pages, `${reference.directory}/`, reference.omit) : []),
      ],
    };
  });
}

/**
 * Lists a link for each page of a directory and a collapsed group for each directory in it, both named as they are.
 */
function listPages(
  pages: ReadonlyArray<string>,
  directory: string,
  omit: Array<string> = []
): Array<DefaultTheme.SidebarItem> {
  const inside: Array<string> = pages
    .filter((page) => page.startsWith(directory))
    .map((page) => page.slice(directory.length));

  return [...new Set(inside.map((page) => page.split("/")[0]))]
    .filter((name) => name !== "index" && !omit.includes(name))
    .sort()
    .map((name) =>
      inside.includes(name)
        ? { text: name, link: `/${directory}${name}` }
        : {
            text: name,
            link: `/${directory}${name}/`,
            collapsed: true,
            items: listPages(pages, `${directory}${name}/`),
          }
    );
}
