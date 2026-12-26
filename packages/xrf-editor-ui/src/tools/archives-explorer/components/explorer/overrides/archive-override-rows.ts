import { ArchiveShadowedCopy, ArchiveWorldEntry } from "@xrf/ipc/types/xrf-editor-archives";
import { XrayAssetContainer } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";

import { getAssetContainerSource } from "@/core/assets/lib/container";

/**
 * Height of every row in CSS pixels, fixed so that the virtualizer never measures one.
 */
export const ARCHIVE_OVERRIDE_ROW_HEIGHT = 28;

/**
 * Kind of a row in the overrides list.
 */
export enum EArchiveOverrideRow {
  /** Overridden engine path, with the number of its copies and their hidden size. */
  PATH = "path",
  /** Copy of the path above it. */
  COPY = "copy",
}

/**
 * Row of an overridden engine path, above its copies.
 */
export interface IArchiveOverridePathRow {
  kind: EArchiveOverrideRow.PATH;
  id: string;
  entry: ArchiveWorldEntry;
  /** Number of copies, including the one the engine loads. */
  copies: number;
  /** Unpacked size of the copies no lookup reaches, in bytes. */
  hiddenSize: number;
}

/**
 * Row of one copy of an overridden path.
 */
export interface IArchiveOverrideCopyRow {
  kind: EArchiveOverrideRow.COPY;
  id: string;
  container: XrayAssetContainer;
  sizeReal: number;
  /** Rank in the search order, counted from one. */
  rank: number;
  /** Whether this is the copy the engine loads. */
  isWinner: boolean;
}

export type TArchiveOverrideRow = IArchiveOverridePathRow | IArchiveOverrideCopyRow;

/**
 * Flattens overridden paths into the rows of the virtualized list.
 *
 * @param entries - Overridden paths, each with the copy the engine loads first.
 * @returns Rows in display order.
 */
export function flattenOverrides(entries: ReadonlyArray<ArchiveWorldEntry>): Array<TArchiveOverrideRow> {
  const rows: Array<TArchiveOverrideRow> = [];

  for (const entry of entries) {
    rows.push({
      copies: entry.shadowed.length + 1,
      entry,
      hiddenSize: entry.shadowed.reduce((total: number, copy: ArchiveShadowedCopy) => total + copy.sizeReal, 0),
      id: entry.name,
      kind: EArchiveOverrideRow.PATH,
    });

    rows.push({
      container: entry.container,
      id: `${entry.name}:0`,
      isWinner: true,
      kind: EArchiveOverrideRow.COPY,
      rank: 1,
      sizeReal: entry.sizeReal,
    });

    entry.shadowed.forEach((copy: ArchiveShadowedCopy, index: number) => {
      rows.push({
        container: copy.container,
        id: `${entry.name}:${index + 1}`,
        isWinner: false,
        kind: EArchiveOverrideRow.COPY,
        rank: index + 2,
        sizeReal: copy.sizeReal,
      });
    });
  }

  return rows;
}

/**
 * Filters overridden paths by name and source.
 *
 * @param entries - Overridden paths to filter.
 * @param filter - Lower-case text to find in the engine path; empty matches everything.
 * @param source - Source that must hold one of the copies, or null for any.
 * @returns Entries that match both.
 */
export function filterOverrides(
  entries: ReadonlyArray<ArchiveWorldEntry>,
  filter: string,
  source: Nullable<string>
): Array<ArchiveWorldEntry> {
  return entries.filter((entry: ArchiveWorldEntry) => {
    if (filter && !entry.name.toLowerCase().includes(filter)) {
      return false;
    }

    if (!source) {
      return true;
    }

    return (
      getAssetContainerSource(entry.container) === source ||
      entry.shadowed.some((copy: ArchiveShadowedCopy) => getAssetContainerSource(copy.container) === source)
    );
  });
}
