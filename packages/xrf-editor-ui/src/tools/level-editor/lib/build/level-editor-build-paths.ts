import { SelectedSceneDescription } from "@xrf/ipc/types/xrf-editor-levels";
import { EXrayRootKind, XrayRoot, XrayRootKind } from "@xrf/ipc/types/xrf-vfs";
import { getPathDirectory, getPathSeparator, isSamePath } from "@xrf/path";
import { Nullable } from "@xrf/types";

/**
 * Level compiler paths for building the open scene.
 */
export interface ILevelEditorBuildPaths {
  /** The scene's `.level`. */
  source: string;
  /** `gamedata\levels\<name>` beside the scene's `rawdata`, where the SDK keeps a scene's build. */
  destination: string;
  /**
   * `gamedata\textures` beside the scene's `rawdata`, read before the game data's textures.
   *
   * A decompile writes impostor strips and details there.
   */
  textures: string;
  /** Objects roots the scene was opened with; empty for `objects` beside it. */
  objects: Array<string>;
  /**
   * Game data of the scene's other game root: the root itself, or an installation's `gamedata`; null without another
   * root.
   */
  gamedata: Nullable<string>;
  /** `gamemtl.xr` of that game data, or null without it. */
  gameMaterials: Nullable<string>;
}

/**
 * Finds the scene's first game root other than the `gamedata` beside its `rawdata`.
 */
export function getLevelEditorGameRoot(scene: SelectedSceneDescription): Nullable<string> {
  const beside: string = getBesideGamedata(scene.source.path);

  return (
    scene.game.roots.roots.map((root: XrayRoot) => root.path).find((root: string) => !isSamePath(root, beside)) ?? null
  );
}

/**
 * Returns the level compiler paths for the open scene, in the layout a decompile writes.
 *
 * @param scene - Open scene.
 * @param gameRootKind - Kind of the {@link getLevelEditorGameRoot} root; when null, the root is taken as game data.
 */
export function getLevelEditorBuildPaths(
  scene: SelectedSceneDescription,
  gameRootKind: Nullable<XrayRootKind>
): ILevelEditorBuildPaths {
  const path: string = scene.source.path;
  const separator: string = getPathSeparator(path);
  const beside: string = getBesideGamedata(path);
  const root: Nullable<string> = getLevelEditorGameRoot(scene);
  const gamedata: Nullable<string> =
    root === null ? null : gameRootKind === EXrayRootKind.INSTALLATION ? joinPath(root, "gamedata") : root;

  return {
    source: path,
    destination: [beside, "levels", scene.name].join(separator),
    textures: [beside, "textures"].join(separator),
    objects: scene.objectsRoots.roots.map((objects: XrayRoot) => objects.path),
    gamedata,
    gameMaterials: gamedata === null ? null : joinPath(gamedata, "gamemtl.xr"),
  };
}

/**
 * Returns the `gamedata` beside the `rawdata` that holds the scene's `levels` directory.
 */
function getBesideGamedata(path: string): string {
  return [getPathDirectory(getPathDirectory(getPathDirectory(path))), "gamedata"].join(getPathSeparator(path));
}

function joinPath(directory: string, name: string): string {
  return [directory.replace(/[\\/]+$/, ""), name].join(getPathSeparator(directory));
}
