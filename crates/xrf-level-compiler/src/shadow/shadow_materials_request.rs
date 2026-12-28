use xray_level::{BuildCformRaycastFace, BuildPrjFile};
use xray_shaders::ShaderCompilerFile;
use xrf_fs::FileSource;

/// Input of [`ShadowMaterials::load`](super::shadow_materials::ShadowMaterials::load).
#[derive(Clone, Copy)]
pub struct ShadowMaterialsRequest<'a> {
  /// Materials, compiler shaders and textures of `build.prj`.
  pub project: &'a BuildPrjFile,
  /// Ray model faces of `build.cform`, in the order its tracer indexes them.
  pub faces: &'a [BuildCformRaycastFace],
  /// Compiler shader library, `shaders_xrlc.xr`.
  pub library: &'a ShaderCompilerFile,
  /// Textures (`$game_textures$`), holding each `.thm` and alpha image.
  pub textures: &'a dyn FileSource,
}
