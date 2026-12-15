use std::collections::BTreeMap;

use xrf_dds::{DdsEncoding, DdsMipChain, ImageFormat, Quality, RgbaImage};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_portable_path;
use xrf_job::JobHandle;
use xrf_level::{BuildCformFile, BuildPrjFile, LevelCformFile, LevelFile, LevelGeomFile, LevelLightsFile};
use xrf_shaders::ShaderCompilerFile;

use crate::compile::compiler_output::CompilerOutput;
use crate::compile::level_compile_context::LevelCompileContext;
use crate::compile::level_compile_phases::LevelCompilePhases;
use crate::compile::level_compile_step_output::LevelCompileStepOutput;
use crate::compile::level_compile_step_run::LevelCompileStepRun;
use crate::geometry::level::geometry_level::GeometryLevel;
use crate::geometry::level::geometry_level_request::GeometryLevelRequest;
use crate::geometry::level::geometry_step_run::GeometryStepRun;
use crate::input::compiler_texture::CompilerTexture;
use crate::input::compiler_textures::CompilerTextures;
use crate::light::lightmap::atlas::lightmap_faces::LightmapFaces;
use crate::ray::ray_tracing::RayTracing;

/// A compile's geometry step, xrLC's part ([`GeometryLevel`]), with the light step where the compile runs it: the
/// level's files, lightmap pages and implicit maps from `build.prj`, `shaders_xrlc.xr` and the textures.
pub(crate) struct GeometryStep;

impl GeometryStep {
  /// The files the step always writes in the level's directory.
  pub(crate) const OUTPUTS: [&'static str; 6] = [
    LevelFile::FILE_NAME,
    LevelGeomFile::FILE_NAME,
    LevelGeomFile::DETAIL_FILE_NAME,
    LevelCformFile::FILE_NAME,
    BuildCformFile::FILE_NAME,
    LevelLightsFile::FILE_NAME,
  ];

  /// The prefix of every lightmap page's file, as many as the compile bakes.
  pub(crate) const LIGHTMAP_FAMILY: &'static str = "lmap#";

  /// The `.dds` textures an implicitly lit texture's maps are written as below the level's directory: its base with the
  /// hemisphere in alpha, then its lightmap.
  pub(crate) fn get_implicit_textures(name: &str) -> [String; 2] {
    [String::from(name), format!("{name}_lm")]
  }

  /// Compiles the level and answers what xrLC writes, its light baked with rays traced by `light` where given, else
  /// neutral. `on_ray_model` takes `build.cform`'s bytes as soon as they are made.
  ///
  /// # Errors
  ///
  /// Returns an error when a texture does not read, a phase refuses the project, the bake fails, the job is cancelled,
  /// or a file does not encode.
  pub(crate) fn run(
    context: &LevelCompileContext<'_>,
    job: &JobHandle,
    light: Option<RayTracing<'_>>,
    on_ray_model: impl FnOnce(&[u8]),
  ) -> XrfResult<GeometryStepRun> {
    let project: &BuildPrjFile = context.get_project()?;
    let library: &ShaderCompilerFile = context.get_library()?;
    let textures: Vec<CompilerTexture> = CompilerTexture::resolve_all(project, context.textures)?;

    job.check_cancelled()?;

    let mut ray_model: Vec<u8> = Vec::new();
    let mut compiled: GeometryLevel = GeometryLevel::compile(
      &GeometryLevelRequest {
        project,
        library,
        textures: &textures,
        texture_files: context.textures,
        quality: context.settings.light_quality,
        light,
        job,
      },
      |model| {
        ray_model = CompilerOutput::encode(|writer| model.write(writer))?;
        on_ray_model(&ray_model);

        Ok(())
      },
    )?;

    job.check_cancelled()?;

    let mut phases: LevelCompilePhases = LevelCompilePhases::of(std::mem::take(&mut compiled.phases));
    let files: BTreeMap<String, Vec<u8>> = phases.time("files", || Self::encode_files(&compiled, ray_model))?;

    Ok(GeometryStepRun {
      output: LevelCompileStepOutput {
        run: LevelCompileStepRun::GeometryCompiler { stats: compiled.stats },
        files,
        phases: phases.into_phases(),
      },
      bake: compiled.light,
    })
  }

  /// The files of the compiled level, by their paths in the level's directory, each lightmap and implicit map encoded;
  /// `ray_model` is `build.cform`'s, encoded already.
  ///
  /// # Errors
  ///
  /// Returns an error when a file does not encode.
  fn encode_files(compiled: &GeometryLevel, ray_model: Vec<u8>) -> XrfResult<BTreeMap<String, Vec<u8>>> {
    let collision = compiled.get_collision_file()?;
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    files.insert(
      String::from(LevelFile::FILE_NAME),
      CompilerOutput::encode(|writer| compiled.record.write(writer))?,
    );
    files.insert(
      String::from(LevelGeomFile::FILE_NAME),
      CompilerOutput::encode(|writer| compiled.geometry.write(writer))?,
    );
    files.insert(
      String::from(LevelGeomFile::DETAIL_FILE_NAME),
      CompilerOutput::encode(|writer| compiled.fast.write(writer))?,
    );
    files.insert(
      String::from(LevelCformFile::FILE_NAME),
      CompilerOutput::encode(|writer| collision.write_with_geometry(&compiled.collision, writer))?,
    );
    files.insert(String::from(BuildCformFile::FILE_NAME), ray_model);
    files.insert(
      String::from(LevelLightsFile::FILE_NAME),
      CompilerOutput::encode(|writer| compiled.lights.write(writer))?,
    );

    let side: u32 = compiled.lightmaps.side;

    for (page, pair) in (0..).zip(&compiled.lightmaps.pages) {
      for (name, texels) in LightmapFaces::get_textures(page)
        .iter()
        .zip([&pair.first, &pair.second])
      {
        files.insert(format!("{name}.dds"), Self::encode_texture(texels, side, side)?);
      }
    }

    for map in &compiled.implicit_maps {
      for (name, texels) in Self::get_implicit_textures(&map.name)
        .iter()
        .zip([&map.base, &map.lightmap])
      {
        files.insert(
          format_portable_path(CompilerTextures::get_path(name, "dds")?),
          Self::encode_texture(texels, map.width, map.height)?,
        );
      }
    }

    Ok(files)
  }

  /// A lightmap texture as BC3 with no mips, the DXT5 of `CLightmap::Save` and the implicit maps.
  fn encode_texture(texels: &[[u8; 4]], width: u32, height: u32) -> XrfResult<Vec<u8>> {
    let image: RgbaImage = RgbaImage::from_raw(width, height, texels.as_flattened().to_vec())
      .ok_or_else(|| XrfError::internal("A lightmap texture holds as many texels as its size"))?;

    DdsEncoding::new(ImageFormat::BC3RgbaUnorm, Quality::Normal)
      .encode(&DdsMipChain::from_levels(vec![image])?)?
      .write_to_bytes()
  }
}
