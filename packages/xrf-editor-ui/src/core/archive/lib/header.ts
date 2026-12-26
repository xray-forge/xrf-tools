import { ArchivePackHeader, ArchivePackHeaderEntry } from "@xrf/ipc/types/xrf-archive-pack";
import { Nullable } from "@xrf/types";

/**
 * Header key for the path an archive mounts at.
 */
export const HEADER_ENTRY_POINT: string = "entry_point";

/**
 * Header key for whether the engine mounts the archive at startup.
 */
export const HEADER_AUTO_LOAD: string = "auto_load";

/**
 * Header keys with their own controls, left out of the custom values.
 */
export const RESERVED_HEADER_KEYS: ReadonlyArray<string> = [HEADER_ENTRY_POINT, HEADER_AUTO_LOAD];

/**
 * Entry point of a packed `gamedata` tree, as the engine expects it.
 */
export const DEFAULT_ENTRY_POINT: string = "$fs_root$\\gamedata\\";

/**
 * Header of an ordinary `gamedata` set, mirroring the default of `ArchivePackHeader`.
 */
export const DEFAULT_HEADER: ArchivePackHeader = [
  { key: HEADER_AUTO_LOAD, value: "true" },
  { key: HEADER_ENTRY_POINT, value: DEFAULT_ENTRY_POINT },
];

/**
 * Returns whether two header keys are the same to an editor, ignoring case and surrounding whitespace.
 *
 * The engine matches keys exactly. The editor is stricter, so it refuses a duplicate in another case, and a control
 * replaces such a key with the engine's spelling. `ArchivePackHeader::with_overrides` folds keys the same way, and the
 * packer refuses a header with one key twice in any case.
 *
 * @param left - Key, as written.
 * @param right - Other key, as written.
 */
export function isSameHeaderKey(left: string, right: string): boolean {
  return left.trim().toLowerCase() === right.trim().toLowerCase();
}

/**
 * Returns whether a header key has its own control in the editor.
 *
 * @param key - Header key, as written.
 */
export function isReservedHeaderKey(key: string): boolean {
  return RESERVED_HEADER_KEYS.some((reserved: string) => isSameHeaderKey(key, reserved));
}

/**
 * Reads the first value of a header key.
 *
 * @param header - Header entries, or `null` for volumes without a header.
 * @param key - Key to read, ignoring case.
 * @returns Value, or `null` when the key is absent or its value is empty.
 */
export function readHeaderValue(header: Nullable<ArchivePackHeader>, key: string): Nullable<string> {
  return header?.find((entry: ArchivePackHeaderEntry) => isSameHeaderKey(entry.key, key))?.value || null;
}

/**
 * Replaces a header value in place, or appends it when the key is absent.
 *
 * The value is kept as typed, even empty, so a field cleared for retyping keeps its row. Use {@link removeHeaderEntry}
 * to remove a key.
 *
 * @param header - Current header entries, or `null` for none.
 * @param key - Key to replace, matched ignoring case and written as given.
 * @param value - Value to write.
 * @returns Updated header, without later entries of the same key.
 */
export function writeHeaderValue(header: Nullable<ArchivePackHeader>, key: string, value: string): ArchivePackHeader {
  const written: ArchivePackHeaderEntry = { key, value };
  const entries: ArchivePackHeader = [];
  let isReplaced: boolean = false;

  for (const entry of header ?? []) {
    if (!isSameHeaderKey(entry.key, key)) {
      entries.push(entry);
    } else if (!isReplaced) {
      // A repeated key collapses into the first, which is the one `readHeaderValue` reads.
      isReplaced = true;
      entries.push(written);
    }
  }

  if (!isReplaced) {
    entries.push(written);
  }

  return entries;
}

/**
 * Removes every entry of a key.
 *
 * @param header - Current header entries, or `null` for none.
 * @param key - Key to remove, ignoring case.
 * @returns Updated header, or `null` when it is empty, which writes volumes without a header.
 */
export function removeHeaderEntry(header: Nullable<ArchivePackHeader>, key: string): Nullable<ArchivePackHeader> {
  const entries: ArchivePackHeader = (header ?? []).filter(
    (entry: ArchivePackHeaderEntry) => !isSameHeaderKey(entry.key, key)
  );

  return entries.length ? entries : null;
}

/**
 * Reads a header flag.
 *
 * @param header - Header entries, or `null` for none.
 * @param key - Key to read, ignoring case.
 * @returns Whether the value is `true`, `on`, `yes` or `1`, ignoring case.
 */
export function readHeaderFlag(header: Nullable<ArchivePackHeader>, key: string): boolean {
  const value: Nullable<string> = readHeaderValue(header, key);

  return value !== null && ["true", "on", "yes", "1"].includes(value.toLowerCase());
}

/**
 * Writes a header flag as explicit `true` or `false`.
 *
 * @param header - Current header entries, or `null` for none.
 * @param key - Key to replace.
 * @param isEnabled - Flag value.
 * @returns Updated header.
 */
export function writeHeaderFlag(
  header: Nullable<ArchivePackHeader>,
  key: string,
  isEnabled: boolean
): ArchivePackHeader {
  return writeHeaderValue(header, key, isEnabled ? "true" : "false");
}
