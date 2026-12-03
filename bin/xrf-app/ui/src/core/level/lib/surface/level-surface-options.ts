/** How the surfaces of a level are drawn while a toggle is on. */
export interface ILevelSurfaceOptions {
  isWireframe: boolean;
  /**
   * Whether the hemisphere occlusion xrLC baked into the level is applied, or the level is drawn under the viewer's
   * own light alone.
   */
  isBaked: boolean;
  /** Whether surfaces shade with the bump pairs their base textures declare, or flat for comparison. */
  isNormalMapped: boolean;
  /** Whether the wall marks xrLC compiled into the surfaces composite over them, or the surfaces show bare. */
  isWallmarked: boolean;
}

export const DEFAULT_LEVEL_SURFACE_OPTIONS: ILevelSurfaceOptions = {
  isBaked: true,
  isNormalMapped: true,
  isWallmarked: true,
  isWireframe: false,
};
