import * as path from "@tauri-apps/api/path";
import { systemCommands } from "@xrf/ipc/commands/system";
import { Nullable } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";

/**
 * Suggests a path for a tool's results: a directory named after the tool, under the default output root.
 *
 * @param tool - Tool that writes the results.
 * @param fileName - File inside that directory, when the field names a file.
 * @returns Suggested path, or null when the backend gives no root.
 */
export async function resolveOutputPath(tool: EToolId, fileName?: string): Promise<Nullable<string>> {
  const root: Nullable<string> = await getDefaultOutputRoot();

  if (!root) {
    return null;
  }

  return fileName ? path.resolve(root, tool, fileName) : path.resolve(root, tool);
}

/**
 * Reads the default output root, or null when the backend has none or fails.
 *
 * The backend chooses it, since only it knows the executable's location and whether that directory is writable.
 */
async function getDefaultOutputRoot(): Promise<Nullable<string>> {
  try {
    return await systemCommands.getDefaultOutputRoot();
  } catch {
    return null;
  }
}
