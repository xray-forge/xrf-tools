import { Nullable } from "@xrf/types";

import { EToolGroupId, EToolPlatform, IToolDescriptor, IToolGroup } from "@/core/routing/tool";

/**
 * Tool with its group, which ranked results no longer show by position.
 */
export interface ICatalogEntry {
  tool: IToolDescriptor;
  group: IToolGroup;
}

/**
 * Tools shown together under one group heading.
 */
export interface ICatalogSection {
  /** Platform of the section, or null for ranked results, which mix platforms. */
  platform: Nullable<EToolPlatform>;
  /** Group of the section, or null for ranked results, which mix groups. */
  group: Nullable<IToolGroup>;
  entries: Array<ICatalogEntry>;
}

/**
 * Group filter with the number of tools it leaves.
 */
export interface ICatalogGroupFilter {
  group: IToolGroup;
  count: number;
}

/**
 * Groups the tools into catalog sections, platform by platform.
 *
 * @param tools - Tools the catalog offers.
 * @param groups - Groups in display order.
 * @returns One section per platform and group with tools, in the order of the platforms and then the groups.
 */
export function toCatalogSections(
  tools: ReadonlyArray<IToolDescriptor>,
  groups: ReadonlyArray<IToolGroup>
): Array<ICatalogSection> {
  return Object.values(EToolPlatform)
    .flatMap((platform: EToolPlatform) =>
      groups.map((group: IToolGroup): ICatalogSection => ({
        platform,
        group,
        entries: tools
          .filter((tool: IToolDescriptor) => tool.platform === platform && tool.group === group.id)
          .map((tool: IToolDescriptor): ICatalogEntry => ({ tool, group })),
      }))
    )
    .filter((section: ICatalogSection) => section.entries.length > 0);
}

/**
 * Checks whether a section is the first of the X-Ray tools, which the X-Ray heading precedes.
 */
export function isXrayStart(sections: ReadonlyArray<ICatalogSection>, index: number): boolean {
  return sections[index].platform === EToolPlatform.XRAY && sections[index - 1]?.platform !== EToolPlatform.XRAY;
}

/**
 * Puts ranked results into one section without a heading.
 *
 * @param entries - Results in rank order.
 * @returns The single section, or none when nothing matched.
 */
export function toRankedSections(entries: Array<ICatalogEntry>): Array<ICatalogSection> {
  return entries.length ? [{ platform: null, group: null, entries }] : [];
}

/**
 * Creates one filter per group, counting its tools on every platform.
 *
 * @param sections - Sections to count.
 * @param groups - Groups in display order.
 * @returns One filter per group with tools, in group order.
 */
export function toCatalogGroupFilters(
  sections: ReadonlyArray<ICatalogSection>,
  groups: ReadonlyArray<IToolGroup>
): Array<ICatalogGroupFilter> {
  return groups
    .map((group: IToolGroup): ICatalogGroupFilter => ({
      group,
      count: getCatalogEntries(sections).filter((entry: ICatalogEntry) => entry.group.id === group.id).length,
    }))
    .filter(({ count }: ICatalogGroupFilter) => count > 0);
}

/**
 * Lists the entries of all sections, in order.
 */
export function getCatalogEntries(sections: ReadonlyArray<ICatalogSection>): Array<ICatalogEntry> {
  return sections.flatMap((section: ICatalogSection) => section.entries);
}

/**
 * Formats the number of tools and groups shown, as in `12 tools · 3 groups`.
 *
 * @param sections - Sections left by the group filter.
 * @param selectedGroupId - Selected group, or null for all, which adds the number of groups.
 */
export function getCatalogSummary(
  sections: ReadonlyArray<ICatalogSection>,
  selectedGroupId: Nullable<EToolGroupId>
): string {
  const count: number = sections.reduce((total: number, section: ICatalogSection) => total + section.entries.length, 0);
  const parts: Array<string> = [`${count} ${count === 1 ? "tool" : "tools"}`];

  // With one group selected the count would always be "1 group", which its chip already shows.
  if (!selectedGroupId) {
    // A group with tools on both platforms has two sections.
    const groupCount: number = new Set(sections.map(({ group }: ICatalogSection) => group?.id)).size;

    parts.push(`${groupCount} ${groupCount === 1 ? "group" : "groups"}`);
  }

  return parts.join(" · ");
}

/**
 * Returns the text a search ranks an entry by.
 */
export function toCatalogSearchText(entry: ICatalogEntry): string {
  return entry.tool.label;
}

/**
 * Returns text that also matches an entry but ranks below its label.
 *
 * The description and the group name let "icons" find the sprite tools, whose labels only say "sprite".
 */
export function toCatalogSecondaryText(entry: ICatalogEntry): string {
  return `${entry.tool.description} ${entry.group.label}`;
}
