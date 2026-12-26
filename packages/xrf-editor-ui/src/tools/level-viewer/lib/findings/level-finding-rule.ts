/**
 * Group of a level problem, by the loading stage it comes from.
 *
 * Texture problems have their own groups in `ELevelTextureFindingRule`.
 */
export enum ELevelFindingRule {
  /** Shader table entry drawn without its shader: no readable library, an unknown name, or an unsupported blender. */
  SURFACE = "surface",
  /** Drawable that the packer could not read, so it is not drawn. */
  DRAWABLE = "drawable",
  /** Visual of spawned objects that could not be read, so none of them is drawn. */
  SPAWN = "spawn",
}
