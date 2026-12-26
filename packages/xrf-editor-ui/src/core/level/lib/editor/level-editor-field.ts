/**
 * Storage ids of the level editor's open form fields.
 *
 * The form reads them, and other tools write them to pass a scene to it.
 */
export enum ELevelEditorField {
  /** `.level` file of the scene. */
  SCENE = "scene",
  /** Roots of the scene's library objects, stored as a list through `PATH_LIST_CODEC`. */
  OBJECTS = "objects",
  /** Game roots of textures and configs, stored as a list through `PATH_LIST_CODEC`. */
  GAME = "game",
}
