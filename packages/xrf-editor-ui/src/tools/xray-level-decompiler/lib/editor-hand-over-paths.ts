import { getPathDirectory, getPathSeparator } from "@xrf/path";
import { Nullable } from "@xrf/types";

/**
 * Level editor form paths for a scene that a decompile wrote.
 */
export interface IEditorHandOverPaths {
  /** `.level` file of the scene. */
  scene: string;
  /** Roots of the scene's objects, in search order; empty for `objects` beside the scene's directory. */
  objects: Array<string>;
}

/**
 * Returns the paths that open a decompiled scene in the level editor.
 *
 * The root of the decompile's own objects comes first, then the libraries. Without a library or an objects root the
 * list is empty, which the editor reads as `objects` beside the scene's directory, where the decompile wrote them.
 *
 * @param scene - `.level` file that the decompile wrote.
 * @param objects - Objects root of the level's own objects, or null for `objects` beside the scene's directory.
 * @param libraries - Libraries that the decompile placed objects from. They are trimmed, and blank ones are dropped.
 */
export function getEditorHandOverPaths(
  scene: string,
  objects: Nullable<string>,
  libraries: ReadonlyArray<string>
): IEditorHandOverPaths {
  const placed: Array<string> = libraries.map((library: string) => library.trim()).filter(Boolean);

  if (objects === null && placed.length === 0) {
    return { scene, objects: [] };
  }

  const own: string = objects ?? [getPathDirectory(getPathDirectory(scene)), "objects"].join(getPathSeparator(scene));

  return { scene, objects: [own, ...placed] };
}
