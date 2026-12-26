import { TextureCatalog } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

/**
 * Creates the status bar segments of the open roots.
 *
 * @param catalog - Listing of the roots, or null for a single texture.
 * @param textureCount - Number of textures in the tree, without the halves of declared pairs.
 * @param describedCount - Number of descriptors read so far.
 * @returns The segments, in display order.
 */
export function describeTexturesStatus(
  catalog: Nullable<TextureCatalog>,
  textureCount: number,
  describedCount: number
): Array<string> {
  if (!catalog) {
    return ["One texture"];
  }

  // Descriptors are never read for a loose listing, so a count of zero would be misleading. The way its rows are named
  // is shown instead.
  const status: Array<string> =
    catalog.mode === "looseDirectory"
      ? [`${textureCount} textures`, "listed by path"]
      : [`${textureCount} textures`, `${describedCount} descriptors`];

  if (catalog.mode !== "looseDirectory" && catalog.outsideTexturesCount) {
    status.push(`${catalog.outsideTexturesCount} outside textures\\`);
  }

  // Files whose name is not Unicode are not listed, since the name could not be sent back to read them.
  if (catalog.unnamedCount) {
    status.push(`${catalog.unnamedCount} unnamed files`);
  }

  return status;
}
