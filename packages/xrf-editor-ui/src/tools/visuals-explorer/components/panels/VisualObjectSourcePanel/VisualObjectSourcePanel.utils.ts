import { EObjectInference, ObjectInference } from "@xrf/ipc/types/xray-object-rawdata";

/**
 * Text of each value the decompiler guesses because an OGF does not store it.
 */
const INFERENCE_LABELS: Readonly<Record<ObjectInference, string>> = {
  [EObjectInference.BONE_LENGTHS]: "Bone lengths: the SDK's 0.5, an OGF stores none",
  [EObjectInference.HALVED_FACE]: "Halved face: a lone face split in two, as the Level Editor needs two",
  [EObjectInference.MESH_NAME]: "Mesh name: `skin` for a skeleton, `mesh` for a static object",
  [EObjectInference.MOTION_CURVES]: "Motion curves: keyed at every frame, the authored curves are not stored",
  [EObjectInference.MOTION_LENGTHS]: "Motion lengths: one frame longer than declared, as the keys hold",
  [EObjectInference.SMOOTHING]: "Smoothing: where the stored normals agree",
  [EObjectInference.SURFACE_COMPILER_SHADERS]: "Compiler shaders: the Actor Editor's `default`",
  [EObjectInference.SURFACE_GAME_MATERIALS]: "Game materials: the Actor Editor's `default`",
  [EObjectInference.SURFACE_NAMES]: "Surface names: after their textures",
  [EObjectInference.TWO_SIDED_SURFACES]: "Two-sided surfaces: where faces came in mirrored pairs",
};

/**
 * Describes a value the decompiler guessed instead of reading.
 *
 * @param inference - Kind of guess.
 * @returns The guessed value and the way it was chosen.
 */
export function describeObjectInference(inference: ObjectInference): string {
  return INFERENCE_LABELS[inference];
}
