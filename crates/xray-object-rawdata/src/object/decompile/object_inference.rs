use serde::{Deserialize, Serialize};

/// Value of a decompiled object that its source did not store, inferred or defaulted by the decompiler.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ObjectInference {
  /// Surfaces are named after their texture, since the authored names are not exported.
  SurfaceNames,
  /// Every surface has the Actor Editor's `default` compiler shader.
  SurfaceCompilerShaders,
  /// Every surface has the Actor Editor's `default` game material.
  SurfaceGameMaterials,
  /// The mesh is named `skin` in a skinned object, as in the SDK, or `mesh` in a static one, which the SDK names after
  /// the object.
  MeshName,
  /// Every bone has the SDK's default length of 0.5, since an OGF stores none.
  BoneLengths,
  /// Smoothing edge flags come from where the normals of welded corners agree.
  Smoothing,
  /// A surface is two-sided where its faces came in mirrored pairs.
  TwoSidedSurfaces,
  /// Motions are keyed linearly at every frame, since the OGF keeps the sampled poses alone.
  ///
  /// The authored curves and the bones that kept their world orientation are lost.
  MotionCurves,
  /// A motion holding one key per bone more than it declares takes the length of its keys.
  ///
  /// `blender-xray` declares one frame fewer than it samples for an action starting between frames, which the engine
  /// misreads.
  MotionLengths,
  /// The mesh held fewer than 4 points or 2 faces, which the Level Editor refuses, so each face comes back halved.
  ///
  /// The halves meet at the middle of the longest edge and cover the same area.
  HalvedFace,
}
