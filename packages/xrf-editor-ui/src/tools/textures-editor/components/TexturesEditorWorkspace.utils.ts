import { AssetTextureShape } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

/**
 * Creates the status bar segments of the open texture.
 *
 * @param description - Open texture, or null when none is.
 * @returns The segments, in display order.
 */
export function describeEditedTextureStatus(description: Nullable<TextureDescription>): Array<string> {
  if (!description) {
    return [];
  }

  const status: Array<string> = [description.reference];
  const shape: Nullable<AssetTextureShape> = description.base?.shape ?? null;

  if (shape) {
    status.push(`${shape.width}x${shape.height}`, shape.format);
  }

  status.push(description.hasDescriptor ? "has descriptor" : "no descriptor");

  return status;
}
