/**
 * Surface drawing options of a level.
 */
export interface ILevelSurfaceOptions {
  isWireframe: boolean;
  /**
   * Whether the hemisphere occlusion baked by xrLC is applied.
   */
  isBaked: boolean;
  /** Whether surfaces use the bump maps of their base textures. */
  isNormalMapped: boolean;
  /** Whether the wall marks compiled by xrLC are drawn over the surfaces. */
  isWallmarked: boolean;
}

export const DEFAULT_LEVEL_SURFACE_OPTIONS: ILevelSurfaceOptions = {
  isBaked: true,
  isNormalMapped: true,
  isWallmarked: true,
  isWireframe: false,
};
