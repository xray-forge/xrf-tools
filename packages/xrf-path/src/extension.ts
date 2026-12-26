import { getPathName } from "#/separator";

/**
 * Reads the extension of a file name by X-Ray's rule: a leading dot starts an extension, as in `shaders\r1\.s`.
 *
 * @param name - Engine entry name or host file name, `\` or `/` separated.
 * @returns The extension without its dot, or an empty string when the name has none.
 */
export function getFileExtension(name: string): string {
  // Only the last segment counts, so a dot in a directory name is not read as the extension.
  const segment: string = getPathName(name);
  const dot: number = segment.lastIndexOf(".");

  return dot < 0 ? "" : segment.slice(dot + 1);
}

/**
 * Reads the extension of a file name in lower case, since the engine compares it without case.
 *
 * @param name - Engine entry name or host file name, `\` or `/` separated.
 * @returns The lower-case extension without its dot, or an empty string when the name has none.
 */
export function getFoldedFileExtension(name: string): string {
  return getFileExtension(name).toLowerCase();
}
