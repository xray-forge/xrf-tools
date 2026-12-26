/**
 * Storage ids of the level compiler's path fields.
 *
 * The form reads them, and other tools write them to pass a scene to it.
 */
export enum ELevelCompilerField {
  /** `.level` file of the scene. */
  SOURCE = "source",
  /** Level directory the build writes into. */
  DESTINATION = "destination",
  /** Game material library, `gamemtl.xr`. */
  GAME_MATERIALS = "game-materials",
  /** Textures root read before the one of the game data. */
  TEXTURES = "textures",
  /** Roots of the scene's objects, stored as a list through `PATH_LIST_CODEC`. */
  OBJECTS = "objects",
  /** Game data the compilers read libraries and textures from. */
  GAMEDATA = "gamedata",
}
