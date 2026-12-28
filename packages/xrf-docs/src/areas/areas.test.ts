import { describe, expect, it } from "@jest/globals";

import { AREAS, getAreaTitle } from "#/areas/areas";

describe("AREAS", () => {
  it.each(AREAS.map((area) => [area.title, area] as const))("keeps the sidebar of %s to its own pages", (_, area) => {
    const links: Array<string | undefined> = area.sidebar.flatMap((group) => group.items ?? []).map(({ link }) => link);

    expect(links).toContain(`/${area.id}/`);
    expect(links.filter((link) => !link?.startsWith(`/${area.id}/`))).toEqual([]);
  });
});

describe("getAreaTitle", () => {
  it("names the area of a page, and none for the home page", () => {
    expect(getAreaTitle("cli/")).toBe("CLI");
    expect(getAreaTitle("cli/level/build")).toBe("CLI");
    expect(getAreaTitle("")).toBeNull();
    expect(getAreaTitle("404")).toBeNull();
  });
});
