use xrf_error::XrfResult;
use xrf_geometry::BvhTracer;
use xrf_level::BuildCformFile;

use crate::compile::level_compile_context::LevelCompileContext;
use crate::ray::ray_scene::RayScene;
use crate::shadow::shadow_materials::ShadowMaterials;
use crate::shadow::shadow_materials_request::ShadowMaterialsRequest;

/// What a compile's steps trace their rays through: xrLC's ray model, `build.cform`, in a tracer, and how each of its
/// faces meets a ray by the build's `build.prj`, the game data's `shaders_xrlc.xr` and the textures.
pub(crate) struct RayModel {
  pub(crate) tracer: BvhTracer,
  pub(crate) shadows: ShadowMaterials,
}

impl RayModel {
  /// The level's ray model.
  ///
  /// # Errors
  ///
  /// Returns an error when an input is unreadable or the shadow materials cannot be loaded (`ShadowMaterials::load`).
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

  /// The ray model as the compilers trace through it.
  pub(crate) fn get_scene(&self) -> RayScene<'_> {
    RayScene {
      tracer: &self.tracer,
      shadows: &self.shadows,
    }
  }
}
