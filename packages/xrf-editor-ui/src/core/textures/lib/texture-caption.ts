import { formatBytes } from "@xrf/format";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

/**
 * Returns the heading of an open texture: the path of its file, of its descriptor, or its reference.
 *
 * @param description - The open texture.
 */
export function describeTextureName(description: TextureDescription): string {
  return description.texture?.logicalPath ?? description.material?.descriptor?.logicalPath ?? description.reference;
}

/**
 * Formats the note beside an open texture's name: its size in pixels and format.
 *
 * @param descriptor - Base texture file, or null when its bytes could not be read.
 * @returns The note, only the file size when the header did not parse, or null without a file.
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
