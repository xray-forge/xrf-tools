use xray_level::BuildPrjFile;

use crate::input::compiler_shaders::CompilerShaders;
use crate::light::source::light_sources::LightSources;
use crate::shadow::shadow_materials::ShadowMaterials;

/// Input of `LightModels::of` beside the level's ray model.
#[derive(Clone, Copy)]
pub struct LightModelsInput<'a> {
  pub project: &'a BuildPrjFile,
  pub shaders: &'a CompilerShaders,
  pub lights: &'a LightSources,
  /// Shadow materials of the models' own faces, loaded for `LightModels::get_model_faces`.
  pub model_shadows: &'a ShadowMaterials,
  /// Index of each model's first face among those faces.
  pub model_starts: &'a [usize],
  /// Samples a vertex ([`LightQuality::get_model_samples`](crate::LightQuality::get_model_samples)).
  pub samples: u32,
}
