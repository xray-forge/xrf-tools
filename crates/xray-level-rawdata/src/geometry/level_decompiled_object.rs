use xray_editable_level::EditableObjectTransform;
use xray_object_rawdata::ObjectDecompile;

/// Object a decompile writes, and the transform of the scene object placing it.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelDecompiledObject {
  /// Path under `$objects$` without the extension, such as `levels\<level>\<level>_sector_<N>`, which the scene
  /// object's `reference_name` holds.
  pub reference: String,
  /// Origin for a shell, the collision or an occluder; the packet's placement for a ladder or breakable.
  pub transform: EditableObjectTransform,
  /// Compiled file it came from, by path in the level's directory, such as `level.geom` or `meshes/brkbl#<N>.ogf`.
  pub source: String,
  pub decompile: ObjectDecompile,
}
