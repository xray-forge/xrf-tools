import { describe, expect, it } from "@jest/globals";

import type { ISidebarItem } from "#/areas/area";
import { AREAS, getAreaTitle } from "#/areas/areas";

function listLinks(items: ReadonlyArray<ISidebarItem>): Array<string> {
  return items.flatMap(({ items: children, link }) => [...(link ? [link] : []), ...listLinks(children ?? [])]);
}

describe("AREAS", () => {
  it.each(AREAS.map((area) => [area.title, area] as const))("keeps the sidebar of %s to its own pages", (_, area) => {
    const links: Array<string> = listLinks(area.sidebar);

    expect(links).toContain(`/${area.id}/`);
    expect(links.filter((link) => !link.startsWith(`/${area.id}/`))).toEqual([]);
  });
});

describe("getAreaTitle", () => {
  it("names the area of a page, and none for the home page", () => {
    expect(getAreaTitle("cli/")).toBe("CLI");
    expect(getAreaTitle("cli/xray-level/build")).toBe("CLI");
    expect(getAreaTitle("")).toBeNull();
    expect(getAreaTitle("404")).toBeNull();
  });
});
