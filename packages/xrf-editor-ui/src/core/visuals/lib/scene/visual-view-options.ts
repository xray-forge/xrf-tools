/**
 * View toggles of the preview toolbar.
 */
export interface IVisualPreviewViewOptions {
  isWireframe: boolean;
  isGridVisible: boolean;
  isAxesVisible: boolean;
  /** Whether a checkerboard is drawn over the uv coordinates. */
  isCheckerVisible: boolean;
  /** Whether the skeleton is drawn over the mesh. */
  isSkeletonVisible: boolean;
  /** Whether bumped materials are shaded as in the game, instead of flat. */
  isNormalMapped: boolean;
  /** Whether surfaces that read alpha are cut out and blended as in the game, instead of solid. */
  isAlphaVisible: boolean;
}

/**
 * Default view toggles of a preview.
 */
export const DEFAULT_VISUAL_PREVIEW_VIEW_OPTIONS: IVisualPreviewViewOptions = {
  isWireframe: false,
  isGridVisible: true,
  isAxesVisible: false,
  isCheckerVisible: false,
  isSkeletonVisible: false,
  isNormalMapped: true,
  isAlphaVisible: true,
};
