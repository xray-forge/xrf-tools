import {
  ArchivePatchChange,
  ArchivePatchClass,
  ArchivePatchOrigin,
  ArchivePatchResult,
  ArchivePatchSide,
  EArchivePatchOrigin,
} from "@xrf/ipc/types/xrf-archive-pack";
import { Nullable } from "@xrf/types";

/**
 * Row of the changes grid, for one added or modified entry.
 */
export interface IPatchChangeRow {
  /** Class of the change, not its label. */
  class: ArchivePatchClass;
  name: string;
  /** Unpacked size, in bytes. */
  size: number;
  /** Volume set or loose root the entry was read from. */
  origin: string;
}

/**
 * Lists the added entries of a report, then the modified ones.
 *
 * Rows with the same origin share one string, because the report lists each origin once and refers to it by index.
 *
 * @param result - Report of the comparison.
 * @returns Rows in report order within each class.
 */
export function toPatchChangeRows(result: ArchivePatchResult): Array<IPatchChangeRow> {
  const origins: Array<string> = result.origins.map(describeOrigin);

  return [...result.added, ...result.modified].map((change: ArchivePatchChange) => {
    const side: Nullable<ArchivePatchSide> = change.target ?? change.base;

    return {
      class: change.class,
      name: change.name,
      size: side?.size ?? 0,
      origin: side ? (origins[side.origin] ?? "") : "",
    };
  });
}

/**
 * Describes an origin by its path.
 *
 * @param origin - Origin from the report's table.
 * @returns Path of the volume set, or the mount root for loose files.
 */
function describeOrigin(origin: ArchivePatchOrigin): string {
  return origin.kind === EArchivePatchOrigin.ARCHIVE ? origin.path : origin.root;
}
