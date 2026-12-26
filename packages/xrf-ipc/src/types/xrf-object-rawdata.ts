// Auto-generated rust bindings. Do not edit it manually.

/** Value of a decompiled object that its source did not store, inferred or defaulted by the decompiler. */
export enum EObjectInference {
  /** Surfaces are named after their texture, since the authored names are not exported. */
  SURFACE_NAMES = "surfaceNames",
  /** Every surface has the Actor Editor's `default` compiler shader. */
  SURFACE_COMPILER_SHADERS = "surfaceCompilerShaders",
  /** Every surface has the Actor Editor's `default` game material. */
  SURFACE_GAME_MATERIALS = "surfaceGameMaterials",
  /**
   * The mesh is named `skin` in a skinned object, as in the SDK, or `mesh` in a static one, which the SDK names after
   * the object.
   */
  MESH_NAME = "meshName",
  /** Every bone has the SDK's default length of 0.5, since an OGF stores none. */
  BONE_LENGTHS = "boneLengths",
  /** Smoothing edge flags come from where the normals of welded corners agree. */
  SMOOTHING = "smoothing",
  /** A surface is two-sided where its faces came in mirrored pairs. */
  TWO_SIDED_SURFACES = "twoSidedSurfaces",
  /**
   * Motions are keyed linearly at every frame, since the OGF keeps the sampled poses alone.
   *
   * The authored curves and the bones that kept their world orientation are lost.
   */
  MOTION_CURVES = "motionCurves",
  /**
   * A motion holding one key per bone more than it declares takes the length of its keys.
   *
   * `blender-xray` declares one frame fewer than it samples for an action starting between frames, which the engine
   * misreads.
   */
  MOTION_LENGTHS = "motionLengths",
  /**
   * The mesh held fewer than 4 points or 2 faces, which the Level Editor refuses, so each face comes back halved.
   *
   * The halves meet at the middle of the longest edge and cover the same area.
   */
  HALVED_FACE = "halvedFace",
}

/** Every `EObjectInference` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ObjectInference = `${EObjectInference}`;
