import { XrayAssetContainer } from "@xrf/ipc/types/xrf-vfs";
import { toLogicalKey } from "@xrf/path";

/**
 * File the explorer browses, from a volume set or a mounted world.
 *
 * Both `ArchiveFileDescriptor` and `ArchiveWorldEntry` satisfy it without conversion.
 */
export interface IArchiveEntry {
  /** File name with backslash separators, in the subject's own spelling. */
  name: string;
  /** Unpacked size in bytes. */
  sizeReal: number;
  /** Whether the entry is a directory record of a volume rather than a file. */
  isDirectory?: boolean;
  /** Location of the winning copy; absent for an entry of a volume set. */
  container?: XrayAssetContainer;
}

/**
 * Returns the engine identity of an entry.
 *
 * @param entry - Entry to identify.
 * @returns Lower-case name with backslash separators.
 */
export function getEntryEngineIdentity(entry: IArchiveEntry): string {
  return toLogicalKey(entry.name);
}
