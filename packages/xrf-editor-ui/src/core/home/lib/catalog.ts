import { Nullable } from "@xrf/types";

import { EToolGroupId, EToolTag, IToolDescriptor, IToolGroup } from "@/core/routing/tool";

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
 * Tag filter with the number of tools that have the tag.
 */
export interface ICatalogTagFilter {
  tag: EToolTag;
  count: number;
}

/**
 * Creates one filter per tag that any of the tools has, in the order the tags are declared.
 */
export function toCatalogTagFilters(tools: ReadonlyArray<IToolDescriptor>): Array<ICatalogTagFilter> {
  return Object.values(EToolTag)
    .map((tag: EToolTag): ICatalogTagFilter => ({
      tag,
      count: tools.filter((tool: IToolDescriptor) => tool.tag === tag).length,
    }))
    .filter(({ count }: ICatalogTagFilter) => count > 0);
}

/**
 * Groups the tools into catalog sections.
 *
 * @param tools - Tools the catalog offers.
 * @param groups - Groups in display order.
 * @returns One section per group with tools, in group order.
 */
export function toCatalogSections(
  tools: ReadonlyArray<IToolDescriptor>,
  groups: ReadonlyArray<IToolGroup>
): Array<ICatalogSection> {
  return groups
    .map((group: IToolGroup): ICatalogSection => ({
      group,
      entries: tools
        .filter((tool: IToolDescriptor) => tool.group === group.id)
        .map((tool: IToolDescriptor): ICatalogEntry => ({ tool, group })),
    }))
    .filter((section: ICatalogSection) => section.entries.length > 0);
}

/**
 * Puts ranked results into one section without a heading.
 *
 * @param entries - Results in rank order.
 * @returns The single section, or none when nothing matched.
 */
export function toRankedSections(entries: Array<ICatalogEntry>): Array<ICatalogSection> {
  return entries.length ? [{ group: null, entries }] : [];
}

/**
 * Creates one filter per section with a group, in section order.
 */
export function toCatalogGroupFilters(sections: ReadonlyArray<ICatalogSection>): Array<ICatalogGroupFilter> {
  return sections.flatMap(({ group, entries }: ICatalogSection) => (group ? [{ group, count: entries.length }] : []));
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
    parts.push(`${sections.length} ${sections.length === 1 ? "group" : "groups"}`);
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
