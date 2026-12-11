use xrf_fs::FileSource;
use xrf_job::JobHandle;
use xrf_level::BuildPrjFile;
use xrf_shaders::ShaderCompilerFile;

use crate::input::compiler_texture::CompilerTexture;
use crate::light::bake::light_quality::LightQuality;
use crate::ray::ray_tracing::RayTracing;

/// What [`GeometryLevel::compile`](crate::geometry::level::geometry_level::GeometryLevel::compile) compiles a level
/// from, each already read, and whether and how it lights it.
#[derive(Clone, Copy)]
pub(crate) struct GeometryLevelRequest<'a> {
  /// The level's `build.prj`.
  pub(crate) project: &'a BuildPrjFile,
  /// The game data's compiler shaders, `shaders_xrlc.xr`.
  pub(crate) library: &'a ShaderCompilerFile,
  /// Each `build.prj` texture as xrLC loads it.
  pub(crate) textures: &'a [CompilerTexture],
  /// The textures the alpha images and the implicitly lit textures are read from.
  pub(crate) texture_files: &'a dyn FileSource,
  /// How finely the level is lit, which also decides the sky and sun `build.lights` holds.
  pub(crate) quality: LightQuality,
  /// What traces the bake's shadow rays; none for the neutral light
  /// ([`LightDraft`](crate::light::light_draft::LightDraft)).
  pub(crate) light: Option<RayTracing<'a>>,
  /// The job the compile reports progress to and stops on when it is cancelled.
  pub(crate) job: &'a JobHandle,
}
