use serde::{Deserialize, Serialize};

/// Choice the decompile made where the compiled files do not say; one about a part is recorded only when the part holds
/// something it applies to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelSceneInference {
  /// Objects are named `<prefix>_NNNN`, as the editor names new ones, after their file or tool.
  ObjectNames,
  /// Level options are a new level's under the level's name, except the light qualities, which come from the number of
  /// sky and sun lights in `build.lights`.
  LevelOptions,
  /// Without a `level.ltx`, the level serves the game modes of its respawn points, or single player without any.
  GameTypes,
  /// Build parameters are the editor's defaults, but with a weld distance of 0, since the geometry is already welded.
  BuildParameters,
  /// The camera stands at the origin without rotation.
  Camera,
  /// Sound sources take a new source's distances, which the editor reads again from each sound file.
  SoundSourceDistances,
  /// The wall mark tool and its decals take a new tool's brush size and turn.
  WallmarkBrush,
  /// Glows have no rotation and no fixed-size flag, which the compiled level does not keep.
  GlowTransformsAndFlags,
  /// A light's brightness is its diffuse channel of the largest magnitude, with its sign, and its colour the rest; the
  /// compiled level keeps only their product.
  LightBrightness,
  /// A fuzzy light comes back as one light per point.
  LightFuzzyPoints,
  /// A light that is only dynamic is put under `$static`, since the compiled level does not keep its control.
  LightControls,
  /// An entity's volume comes back as an unturned, unscaled shape attached at its position under a generated name.
  EntityShapes,
  /// Static geometry comes back as one object per sector at the origin. Sectors take a new sector's colour, and sectors
  /// and portals generated names.
  SectorShells,
  /// Static surfaces are split by the game material of the collision under them, and take a `shaders_xrlc.xr` compiler
  /// shader that fits, as the sidecar's `geometry.surfaces` records.
  SurfaceDress,
  /// Collision faces no render triangle lies on come back as `<level>_collision`, a mesh per sector, dressed as GSC's
  /// collision-only props (`prop\prop_fake_kollision`, `def_shaders\def_trans_v`, `def_shaders\def_kolizion_vertex`).
  CollisionObject,
  /// `level.hom` comes back as `<level>_hom` with the game material `materials\occ`, and `level.som` as the sound
  /// occluder `<level>_som`. A sound polygon takes the lowest numbered game material with its sound occlusion factor.
  /// Both are dressed with `prop\prop_fake_occ`.
  Occluders,
  /// Each `climable_object` comes back as `<level>_ladder_<N>`, its box less the back face, instead of a spawn point.
  ///
  /// It is dressed as GSC's ladders (`prop\prop_fake_ladder`, `def_shaders\def_trans_v`,
  /// `def_shaders\def_kolizion_vertex`), with `materials\fake_ladders` where the packet keeps no game material.
  Ladders,
  /// Each breakable part `meshes\brkbl#<N>.ogf` comes back as the static object `<level>_breakable_<N>` instead of a
  /// spawn point, without its fragments, which a Build cuts anew at random.
  ///
  /// A part no breakable places comes back as `<level>_unplaced_breakable_<N>`, which the scene does not place.
  BreakableParts,
  /// Library objects found in the static geometry are placed by reference at their best-fitting transform, with one
  /// scale on every axis, and copied beside the scene's objects, as the sidecar's `geometry.instances` records.
  ///
  /// Of two objects drawing the same geometry, the larger is taken, then the one whose reference sorts first.
  LibraryInstances,
  /// Trees come back as multi-use objects `<level>_tree_<N>`, dressed as their first placement lies on the collision
  /// form, with a scene object per placement.
  ///
  /// Impostor strips are cut from the level's atlas as `lod\lod_<model>` and its `_nm`. A model without one draws no
  /// impostor after a rebuild.
  TreeModels,
  /// Each detail model comes back as the first library object, by path, that draws its geometry, at the level's scale
  /// range and flags. One that none draws comes back as `<level>_detail_<N>`, with the part of the atlas it draws from
  /// as its texture.
  ///
  /// The tool takes a density of 0.3, a density factor of 1 and no base texture, colour indices or snap objects, and
  /// the slots' light is zeroed, as the Build does before lighting.
  DetailObjects,
  /// The AI map's generator settings, except the patch size, and its editor settings are a new tool's, since `level.ai`
  /// keeps none.
  AiMapSettings,
  /// The `bound_rect` of `level.ltx` comes back as the level-bound shape `level_bound_NNNN`, one metre tall around
  /// height 0, since the file keeps only x and z.
  MapBound,
  /// Sections of `level.ltx` the Build does not write itself, such as a multiplayer map's anomaly sets, come back as
  /// the build options' text, without blank and `;` lines.
  BuildOptions,
}
