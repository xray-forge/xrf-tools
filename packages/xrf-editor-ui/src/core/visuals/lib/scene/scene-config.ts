/**
 * Colours, sizes and camera of the visual preview.
 */
export interface IVisualPreviewSceneConfig {
  backgroundColor: number;
  gridColor: number;
  /** Colour of the two grid lines that cross at the origin. */
  gridOriginColor: number;
  gridCells: number;
  meshColor: number;
  /** Colour of the skeleton overlay, readable against the mesh and the background. */
  skeletonColor: number;
  /** Colour of the joint selected in the bones panel. */
  highlightColor: number;
  /** Size of the joint marker in pixels, the same at any distance. */
  highlightSize: number;
  /** Vertical field of view in degrees. */
  cameraFieldOfView: number;
  /** Factor of room around a fitted model; 1 leaves none. */
  cameraFitMargin: number;
  /**
   * Direction from the model to the camera, scaled by the fitted distance. A model faces the engine's `+z`, which is
   * the renderer's `-z`, so the camera stands in front of it.
   */
  cameraDirection: [number, number, number];
  /** Number of times the checkerboard repeats across the uv range. */
  checkerRepeat: number;
}

export const DEFAULT_VISUAL_PREVIEW_SCENE_CONFIG: IVisualPreviewSceneConfig = {
  backgroundColor: 0x353535,
  gridColor: 0x505050,
  gridOriginColor: 0x787878,
  gridCells: 25,
  meshColor: 0xb0a999,
  skeletonColor: 0x4fc3f7,
  highlightColor: 0xffb300,
  highlightSize: 9,
  cameraFieldOfView: 50,
  cameraFitMargin: 1.6,
  cameraDirection: [0.6, 0.5, -0.8],
  checkerRepeat: 6,
};
