import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { findLastSeparator } from "@xrf/path";
import { Nullable } from "@xrf/types";

/**
 * Returns the base path of a texture's bump pair: the path of the texture file without its extension.
 *
 * The backend appends `_bump` and `_bump#` to it, as the SDK's generator does.
 *
 * @param description - Texture as the backend resolved it.
 * @returns The base path, or null for a texture without a file on disk, such as an archived one.
 */
export function toBumpTarget(description: Nullable<TextureDescription>): Nullable<string> {
  const path: Nullable<string> = description?.targets?.texture.path ?? null;

  if (!path) {
    return null;
  }

  const dot: number = path.lastIndexOf(".");
  const separator: number = findLastSeparator(path);

  return dot > separator ? path.slice(0, dot) : path;
}
