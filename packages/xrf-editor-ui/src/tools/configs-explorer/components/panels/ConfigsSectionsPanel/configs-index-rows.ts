import { LtxFileStructure, LtxResolvedIndexEntry, LtxStructureEntry } from "@xrf/ipc/types/xrf-ltx-inspect";
import { filterByName } from "@xrf/search";
import { Nullable } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

import { ROOT_SECTION, ROOT_SECTION_LABEL } from "@/tools/configs-explorer/lib/resolved";

/**
 * Row of the sections panel: a section revealed by name, or an entry opened at its line.
 */
export type TConfigsIndexRow = { kind: "section"; name: string } | { kind: "entry"; name: string; line: number };

/**
 * Returns whether a config is a list: keys outside any section, and no sections.
 *
 * @param structure - Open config as parsed.
 * @returns Whether it has keys and no section; false when nothing is open.
 */
export function isListConfig(structure: Nullable<LtxFileStructure>): boolean {
  return Boolean(structure && structure.sections.length === 0 && structure.rootEntries.length > 0);
}

/**
 * Lists the rows of a config as written.
 *
 * @param structure - Open config as parsed.
 * @returns One row per section, or one per entry for a list config.
 */
export function toAuthoredIndex(structure: Nullable<LtxFileStructure>): Array<ITreeNode<TConfigsIndexRow>> {
  if (!structure) {
    return [];
  }

  if (isListConfig(structure)) {
    return structure.rootEntries.map((entry: LtxStructureEntry) => ({
      id: `entry:${entry.line}`,
      label: entry.name,
      payload: { kind: "entry", line: entry.line, name: entry.name },
    }));
  }

  return structure.sections.map((section) => ({
    id: `section:${section.name}`,
    label: section.name,
    payload: { kind: "section", name: section.name },
  }));
}

/**
 * Lists the rows of a resolved document.
 *
 * @param sections - Sections the view shows, already narrowed.
 * @returns One row per section, with a label for the unnamed one.
 */
export function toResolvedIndex(sections: ReadonlyArray<LtxResolvedIndexEntry>): Array<ITreeNode<TConfigsIndexRow>> {
  return sections.map((section: LtxResolvedIndexEntry) => ({
    id: `section:${section.name}`,
    label: section.name === ROOT_SECTION ? ROOT_SECTION_LABEL : section.name,
    payload: { kind: "section", name: section.name },
  }));
}

/**
 * Filters rows by name, keeping their order.
 *
 * @param rows - Rows to filter.
 * @param query - Text of the filter field.
 * @returns The rows whose name matches.
 */
export function filterConfigsIndex(
  rows: ReadonlyArray<ITreeNode<TConfigsIndexRow>>,
  query: string
): Array<ITreeNode<TConfigsIndexRow>> {
  return [...filterByName(rows, query, (row: ITreeNode<TConfigsIndexRow>) => row.payload?.name ?? "")];
}
