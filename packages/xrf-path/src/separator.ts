import { Nullable } from "@xrf/types";

/**
 * Separator of X-Ray logical paths and engine references, such as `ston\ston_beton05`, on every platform.
 */
export const LOGICAL_PATH_SEPARATOR: string = "\\";

/**
 * Separators a host path may use, even mixed, since Windows accepts and returns both.
 *
 * An engine reference uses only {@link LOGICAL_PATH_SEPARATOR}.
 */
export const PATH_SEPARATORS: ReadonlyArray<string> = ["\\", "/"];

/**
 * Matches every position just after a separator of either kind.
 */
const AFTER_SEPARATOR: RegExp = /(?<=[\\/])/;

/**
 * Separator of the keys {@link toComparablePath} returns.
 */
const COMPARISON_SEPARATOR: string = "\\";

/**
 * Finds the last separator of a host path.
 *
 * @param path - Path from the host, in either separator style.
 * @returns The index of the separator, or -1 when the path has none.
 */
export function findLastSeparator(path: string): number {
  return Math.max(...PATH_SEPARATORS.map((separator: string) => path.lastIndexOf(separator)));
}

/**
 * Returns the separator to extend a host path with: a backslash when the path has one, else a forward slash.
 *
 * @param path - Path from the host, in either separator style.
 */
export function getPathSeparator(path: string): string {
  return path.includes("\\") ? "\\" : "/";
}

/**
 * Returns the last segment of a path, which is the file name.
 *
 * @param path - Path from the host, in either separator style.
 * @returns The segment after the last separator, or the whole path when it has none.
 */
export function getPathName(path: string): string {
  return path.slice(findLastSeparator(path) + 1);
}

/**
 * Splits a path after each separator, so a narrow column can break it between names.
 *
 * @param path - Path or engine reference, in either separator style.
 * @returns The segments with their closing separators; joined, they give the path back.
 */
export function splitAfterSeparators(path: string): Array<string> {
  return path.split(AFTER_SEPARATOR);
}

/**
 * Returns the directory of a path.
 *
 * A root keeps its separator, because `C:` alone names the current directory of a drive.
 *
 * @param path - Path from the host, in either separator style.
 * @returns The directory above it, or an empty string when the path has no separator.
 */
export function getPathDirectory(path: string): string {
  const separator: number = findLastSeparator(path);

  if (separator < 0) {
    return "";
  }

  const directory: string = path.slice(0, separator);

  return !directory || directory.endsWith(":") ? path.slice(0, separator + 1) : directory;
}

/**
 * Returns the key under which two spellings of one host path are equal.
 *
 * Separator style, trailing separators and case are folded. Repeated separators stay, since a UNC path opens with `\\`.
 * Use it only to compare, never to store or show.
 *
 * @param path - Path from the host, in either separator style.
 * @returns The comparison key.
 */
export function toComparablePath(path: string): string {
  const unified: string = path.split("/").join(COMPARISON_SEPARATOR);

  let end: number = unified.length;

  while (end > 0 && unified[end - 1] === COMPARISON_SEPARATOR) {
    end -= 1;
  }

  const trimmed: string = unified.slice(0, end);

  // A root keeps its separator, because `C:` alone names the current directory of a drive.
  if (!trimmed || trimmed.endsWith(":")) {
    return (trimmed + COMPARISON_SEPARATOR).toLowerCase();
  }

  return trimmed.toLowerCase();
}

/**
 * Returns whether two host paths name the same thing, compared by {@link toComparablePath}.
 *
 * On Linux, two different paths that vary only in case, or in `\` against `/`, also compare equal.
 *
 * @param left - Path from the host.
 * @param right - Another path from the host.
 */
export function isSamePath(left: string, right: string): boolean {
  return toComparablePath(left) === toComparablePath(right);
}

/**
 * Shortens a path from the front, keeping the tail that tells paths apart.
 *
 * Whole segments are kept. Only a last segment longer than the limit is cut mid-name.
 *
 * @param path - Path from the host, in either separator style.
 * @param limit - Most characters of the result, ellipsis included; below two the path is returned whole.
 * @returns The path, or its tail behind an ellipsis.
 */
export function truncatePathHead(path: string, limit: number): string {
  if (path.length <= limit || limit < 2) {
    return path;
  }

  const segments: Array<string> = splitAfterSeparators(path);

  let tail: string = "";

  for (let index = segments.length - 1; index >= 0; index -= 1) {
    const candidate: string = segments[index] + tail;

    if (candidate.length + 1 > limit) {
      break;
    }

    tail = candidate;
  }

  // A last segment longer than the limit has no separator to break at, so it is cut mid-name.
  return `…${tail || path.slice(path.length - (limit - 1))}`;
}

/**
 * Logical path split into its file name and directory.
 */
export interface ILogicalPathParts {
  /** Last segment, which is the file name. */
  name: string;
  /** Directories above it, or null when the path names a file at the root. */
  directory: Nullable<string>;
}

/**
 * Splits a logical path into its file name and directory.
 *
 * @param path - Engine logical path, `\`-separated.
 * @returns The file name and directory.
 */
export function splitLogicalPath(path: string): ILogicalPathParts {
  const separatorAt: number = path.lastIndexOf(LOGICAL_PATH_SEPARATOR);

  return separatorAt === -1
    ? { directory: null, name: path }
    : { directory: path.slice(0, separatorAt), name: path.slice(separatorAt + 1) };
}

/**
 * Returns the key under which two spellings of one logical path are equal.
 *
 * The engine folds case and reads either separator, so `textures/Act/act_stalker` and `textures\act\act_stalker` name
 * one file. Use it only to compare, never to store or show.
 *
 * @param path - Engine logical path or reference, in either separator style.
 * @returns The key, lower case and `\`-separated.
 */
export function toLogicalKey(path: string): string {
  return path.replaceAll("/", LOGICAL_PATH_SEPARATOR).toLowerCase();
}

/**
 * Returns whether a path lies below a directory, ignoring case and matching whole segments.
 *
 * Separators inside the directory are compared as written, so a nested one must use the path's own style.
 *
 * @param path - Path to test, in either separator style.
 * @param directory - Directory to match, its trailing separators ignored; an empty one holds every path.
 * @returns Whether the path is strictly below the directory.
 */
export function isUnderPathPrefix(path: string, directory: string): boolean {
  if (!directory) {
    return true;
  }

  const name: string = path.toLowerCase();
  const prefix: string = directory.replace(/[\\/]+$/, "").toLowerCase();

  return name.length > prefix.length && name.startsWith(prefix) && /[\\/]/.test(name[prefix.length]);
}
