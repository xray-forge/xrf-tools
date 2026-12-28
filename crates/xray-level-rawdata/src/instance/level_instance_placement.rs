use std::path::PathBuf;

use xray_editable_level::EditableObjectTransform;

use crate::instance::level_instance_mesh::LevelInstanceMesh;

/// Library object found placed in the level's static geometry, which the scene places by reference.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelInstancePlacement {
  /// Reference of the library object.
  pub reference: String,
  /// File the object was read from.
  pub path: PathBuf,
  /// Name of the scene object placing it, empty until the scene names its objects.
  pub object: String,
  /// Meshes with the compiled sectors naming them.
  pub meshes: Vec<LevelInstanceMesh>,
  pub transform: EditableObjectTransform,
  /// Share of its rendered area found in the level, from 0 to 1.
  pub coverage: f64,
  /// Root mean square distance, in metres, between its placed corners and the level's.
  pub error: f64,
  /// Number of level triangles the placement took out of the shells.
  pub triangles: usize,
}
