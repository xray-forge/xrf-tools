/**
 * Group of a texture problem, by what samples the texture.
 */
export enum ELevelTextureFindingRule {
  /** Texture of a drawn surface that could not be resolved properly. */
  TEXTURE = "texture",
  /** Texture used only by grass that could not be resolved properly. */
  GRASS_TEXTURE = "grass-texture",
}
