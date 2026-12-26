use xrf_error::XrfResult;

use crate::scene::host::audio_scene_mesh::AudioSceneMesh;

/// Geometry of a level that shapes its sound: walls, floors and ground, each face with its material.
///
/// The acoustics read it once per scene, on the scene's simulation thread.
pub trait AudioSceneGeometry: Send + Sync + 'static {
  /// Reads the faces that sound meets, in the scene's space.
  ///
  /// # Errors
  ///
  /// Returns an error when the geometry cannot be read, which leaves the scene unoccluded and without reverb.
  fn read_mesh(&self) -> XrfResult<AudioSceneMesh>;
}
