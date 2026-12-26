import { levelsCommands } from "@xrf/ipc/commands/levels";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";

import { withSupportedExtension } from "@/core/path/extension";
import { IFileFilter } from "@/core/path/file-filters";
import {
  ILevelViewerSnapshot,
  parseLevelViewerSnapshot,
  serializeLevelViewerSnapshot,
} from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot";

/**
 * File dialog filters of level view snapshots.
 */
export const LEVEL_VIEWER_SNAPSHOT_FILTERS: Array<IFileFilter> = [
  { extensions: [EXrayExtension.JSON], name: "Level view" },
];

/**
 * Writes a snapshot, adding its extension when the path has none.
 *
 * @param path - Path from the save dialog.
 * @param snapshot - View to write.
 * @returns Path of the written file.
 */
export async function writeLevelViewerSnapshot(path: string, snapshot: ILevelViewerSnapshot): Promise<string> {
  const written: string = withSupportedExtension(path, [EXrayExtension.JSON], EXrayExtension.JSON);

  await levelsCommands.saveView(written, serializeLevelViewerSnapshot(snapshot));

  return written;
}

/**
 * Reads a snapshot from a file.
 *
 * @throws {Error} When the file cannot be read or is not a level view that this build reads.
 */
export async function readLevelViewerSnapshot(path: string): Promise<ILevelViewerSnapshot> {
  return parseLevelViewerSnapshot(await levelsCommands.readView(path));
}
