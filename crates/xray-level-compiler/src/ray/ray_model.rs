use xray_level::BuildCformFile;
use xrf_error::XrfResult;
use xrf_geometry::BvhTracer;

use crate::compile::level_compile_context::LevelCompileContext;
use crate::ray::ray_scene::RayScene;
use crate::shadow::shadow_materials::ShadowMaterials;
use crate::shadow::shadow_materials_request::ShadowMaterialsRequest;

/// Ray model of `build.cform` in a tracer, with its faces' shadow materials.
pub(crate) struct RayModel {
  pub(crate) tracer: BvhTracer,
  pub(crate) shadows: ShadowMaterials,
}

impl RayModel {
  /// Reads the level's ray model.
  ///
  /// # Errors
  ///
  /// Returns an error when an input is unreadable or the shadow materials do not load (`ShadowMaterials::load`).
  pub(crate) fn read(context: &LevelCompileContext<'_>) -> XrfResult<Self> {
    let cform: BuildCformFile = BuildCformFile::read_from_bytes(context.read(BuildCformFile::FILE_NAME)?)?;
    let shadows: ShadowMaterials = ShadowMaterials::load(&ShadowMaterialsRequest {
      project: context.get_project()?,
      faces: &cform.raycast_faces,
      library: context.get_library()?,
      textures: context.textures,
    })?;

    Ok(Self {
      tracer: cform.build_tracer(),
      shadows,
    })
  }

  /// Returns the scene the compilers trace through.
  pub(crate) fn get_scene(&self) -> RayScene<'_> {
    RayScene {
      tracer: &self.tracer,
      shadows: &self.shadows,
    }
  }
}
