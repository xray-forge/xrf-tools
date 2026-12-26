import * as path from "@tauri-apps/api/path";
import { LOGICAL_PATH_SEPARATOR, splitLogicalPath } from "@xrf/path";

/**
 * Returns the directory an extraction writes to: one named after the archive directory, inside the picked one.
 *
 * @param picked - Host directory the user picked.
 * @param prefix - Engine path of the extracted directory; empty for the tree root.
 * @returns Host directory to write to, which is the picked one for the tree root.
 */
export async function resolveDirectoryDestination(picked: string, prefix: string): Promise<string> {
  const name: string = splitLogicalPath(prefix.replaceAll("/", LOGICAL_PATH_SEPARATOR).replace(/\\+$/, "")).name;

  return name ? path.join(picked, name) : picked;
}
