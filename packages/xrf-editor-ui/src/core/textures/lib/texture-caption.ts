import { formatBytes } from "@xrf/format";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

/**
 * What an open texture is called above the view showing it: where its file is.
 *
 * @param description - The open texture.
 * @returns The path to head the view with.
 */
export function describeTextureName(description: TextureDescription): string {
  return description.texture?.logicalPath ?? description.material?.descriptor?.logicalPath ?? description.reference;
}

/**
 * The short note beside an open texture's name: what the file is, in the terms a header has room for.
 *
 * @param descriptor - The base texture file, or null when its bytes could not be reached.
 * @returns What to print beside the name, or null when there is nothing to say.
 */
export function describeTextureCaption(descriptor: Nullable<AssetTextureDescriptor>): Nullable<string> {
  if (!descriptor) {
    return null;
  }

  const { shape, size } = descriptor;

  if (!shape) {
    return formatBytes(size);
  }

  return `${shape.width}×${shape.height} ${shape.format}`;
}
