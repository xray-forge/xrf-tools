import { exists } from "@tauri-apps/plugin-fs";

/**
 * Returns whether a path exists; a path the host refuses to check, out of scope or unreadable, counts as absent.
 */
export async function isPathPresent(path: string): Promise<boolean> {
  return exists(path).catch(() => false);
}
