import { describe, expect, it, jest } from "@jest/globals";
import { act, renderHook, RenderHookResult } from "@testing-library/react";

import { EToolGroupId, EToolId, EToolPlatform, EToolStatus, IToolDescriptor, IToolGroup } from "@/core/routing/tool";

import { ICatalogEntry, ICatalogSection } from "./catalog";
import { IUseToolCatalog, useToolCatalog } from "./use-tool-catalog";

function mockGroup(id: EToolGroupId, label: string): IToolGroup {
  return { accent: { light: "#000000", dark: "#ffffff" }, id, icon: null as never, label };
}

function mockTool(id: EToolId, group: EToolGroupId, label: string): IToolDescriptor {
  return {
    Component: () => null,
    description: `${label} description`,
    group,
    icon: null as never,
    id,
    label,
    path: `/${id}`,
    platform: EToolPlatform.XRF,
    status: EToolStatus.READY,
  };
}

const GROUPS: Array<IToolGroup> = [
  mockGroup(EToolGroupId.ARCHIVES, "Archives"),
  mockGroup(EToolGroupId.SPAWNS, "Spawns"),
];

const TOOLS: Array<IToolDescriptor> = [
  mockTool(EToolId.ARCHIVES_EXPLORER, EToolGroupId.ARCHIVES, "Archives explorer"),
  mockTool(EToolId.ARCHIVES_PACKER, EToolGroupId.ARCHIVES, "Archives packer"),
  { ...mockTool(EToolId.XRAY_SPAWN_EDITOR, EToolGroupId.SPAWNS, "Spawn editor"), platform: EToolPlatform.XRAY },
];

function renderCatalog(
  onSelect: (entry: ICatalogEntry) => void = jest.fn()
): RenderHookResult<IUseToolCatalog, unknown> {
  return renderHook(() => useToolCatalog({ tools: TOOLS, groups: GROUPS, isDevModeEnabled: true, onSelect }));
}

function getLabels(sections: ReadonlyArray<ICatalogSection>): Array<string> {
  return sections.flatMap((section: ICatalogSection) => section.entries.map(({ tool }: ICatalogEntry) => tool.label));
}

describe("useToolCatalog", () => {
  it("opens on every group, each section headed by the group it holds", () => {
    const { result } = renderCatalog();

    expect(result.current.sections.map((section: ICatalogSection) => section.group?.label)).toEqual([
      "Archives",
      "Spawns",
    ]);
    expect(getLabels(result.current.sections)).toEqual(["Archives explorer", "Archives packer", "Spawn editor"]);
  });

  it("narrows the sections to the chosen group, and lets go again", () => {
    const { result } = renderCatalog();

    act(() => result.current.onSelectGroup(EToolGroupId.SPAWNS));

    expect(getLabels(result.current.sections)).toEqual(["Spawn editor"]);
    expect(result.current.summary).toBe("1 tool");

    act(() => result.current.onSelectGroup(null));

    expect(getLabels(result.current.sections)).toEqual(["Archives explorer", "Archives packer", "Spawn editor"]);
  });

  it("keeps every chip on offer while narrowed, so the counts still show what was set aside", () => {
    const { result } = renderCatalog();

    act(() => result.current.onSelectGroup(EToolGroupId.SPAWNS));

    expect(result.current.filters.map(({ group }) => group.label)).toEqual(["Archives", "Spawns"]);
  });

  it("ranks a query into the one section that carries no heading", () => {
    const { result } = renderCatalog();

    act(() => result.current.search.setQuery("archives"));

    expect(result.current.sections).toHaveLength(1);
    expect(result.current.sections[0].group).toBeNull();
    expect(getLabels(result.current.sections)).toEqual(["Archives explorer", "Archives packer"]);
  });

  it("searches inside the chosen group rather than past it", () => {
    const { result } = renderCatalog();

    act(() => result.current.onSelectGroup(EToolGroupId.SPAWNS));
    act(() => result.current.search.setQuery("archives"));

    // "Archives explorer" matches the query but belongs to a group the filter excludes.
    expect(result.current.sections).toEqual([]);
  });

  it("leaves no section to draw when nothing matches, rather than an empty one", () => {
    const { result } = renderCatalog();

    act(() => result.current.search.setQuery("qqq"));

    expect(result.current.sections).toEqual([]);
    expect(result.current.search.total).toBe(0);
  });

  it("counts the catalog it is showing, not the one it came from", () => {
    const { result } = renderCatalog();

    expect(result.current.summary).toBe("3 tools · 2 groups");
  });

  it("hands an accepted result back whole, group included", () => {
    const onSelect = jest.fn();
    const { result } = renderCatalog(onSelect);

    act(() => result.current.search.setQuery("spawn"));
    act(() =>
      result.current.search.onInputKeyDown({
        key: "Enter",
        nativeEvent: new KeyboardEvent("keydown"),
        preventDefault: jest.fn(),
      } as never)
    );

    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onSelect).toHaveBeenCalledWith({
      tool: TOOLS[2],
      group: GROUPS[1],
    });
  });
});
