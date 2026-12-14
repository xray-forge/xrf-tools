use xrf_level::BuildPrjFile;

use crate::input::compiler_shaders::CompilerShaders;
use crate::light::source::light_sources::LightSources;
use crate::shadow::shadow_materials::ShadowMaterials;

/// What lighting a project's multi-use models and placements takes ([`LightModels::of`]) beside the level's ray model:
/// the models, their own faces and the lights.
///
/// [`LightModels::of`]: crate::light::vertex::light_models::LightModels::of
#[derive(Clone, Copy)]
pub struct LightModelsInput<'a> {
  pub project: &'a BuildPrjFile,
  pub shaders: &'a CompilerShaders,
  pub lights: &'a LightSources,
  /// The models' own faces' shadow materials, loaded over [`LightModels::get_model_faces`].
  ///
  /// [`LightModels::get_model_faces`]: crate::light::vertex::light_models::LightModels::get_model_faces
  pub model_shadows: &'a ShadowMaterials,
  /// Where each model's faces start among them.
  pub model_starts: &'a [usize],
  /// The samples each vertex takes ([`LightQuality::get_model_samples`](crate::LightQuality::get_model_samples)).
  pub samples: u32,
}
