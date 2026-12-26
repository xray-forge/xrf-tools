import { ETextureSource, TextureDescription, TextureSource } from "@xrf/ipc/types/xrf-editor-textures";

/**
 * Identifies the texture a source names, independently of the roots it was resolved in.
 *
 * @param source - Source naming the texture.
 * @returns A stable key for comparisons.
 */
export function getTextureSourceKey(source: TextureSource): string {
  return source.kind === ETextureSource.FILE ? `file:${source.path}` : `asset:${source.reference}`;
}

/**
 * Identifies a texture by its source and ordered roots, independently of its display label.
 *
 * @param texture - Source and effective roots returned by the backend.
 * @returns A stable key for comparisons and editor drafts.
 */
export function getTextureIdentity(texture: Pick<TextureDescription, "source" | "roots">): string {
  const { source, roots } = texture;

  return JSON.stringify([
    getTextureSourceKey(source),
    roots.asset,
    roots.roots.map((root) => [root.path, root.mode ?? "auto"]),
  ]);
}
