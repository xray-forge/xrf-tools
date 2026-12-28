use xray_level::BuildPrjFile;
use xray_shaders::ShaderCompilerFile;
use xrf_fs::FileSource;
use xrf_job::JobHandle;

use crate::input::compiler_texture::CompilerTexture;
use crate::light::bake::light_quality::LightQuality;
use crate::ray::ray_tracing::RayTracing;

/// Input of [`GeometryLevel::compile`](crate::geometry::level::geometry_level::GeometryLevel::compile), already read,
/// with the light to bake.
#[derive(Clone, Copy)]
pub(crate) struct GeometryLevelRequest<'a> {
  /// The level's `build.prj`.
  pub(crate) project: &'a BuildPrjFile,
  /// Compiler shaders of the game data, `shaders_xrlc.xr`.
  pub(crate) library: &'a ShaderCompilerFile,
  /// Textures of `build.prj` as xrLC loads them.
  pub(crate) textures: &'a [CompilerTexture],
  /// Source of the images of the alpha and implicitly lit textures.
  pub(crate) texture_files: &'a dyn FileSource,
  /// Quality of the light, which also decides the sky and sun in `build.lights`.
  pub(crate) quality: LightQuality,
  /// Tracer of the bake's shadow rays, or `None` for neutral light
  /// ([`LightDraft`](crate::light::light_draft::LightDraft)).
  pub(crate) light: Option<&'a RayTracing>,
  /// Job that receives progress and can cancel the compile.
  pub(crate) job: &'a JobHandle,
}
