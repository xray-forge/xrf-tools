use xray_gamemtl::GameMtlFile;
use xray_shaders::ShaderCompilerFile;
use xrf_error::{XrfError, XrfResult};

use crate::provenance::level_scene_libraries::LevelSceneLibraries;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_source_file::LevelSourceFile;
use crate::scene::steps::level_inference_libraries::LevelInferenceLibraries;
use crate::surfaces::level_surfaces::LevelSurfaces;

/// Game material and compiler shader libraries a level's geometry is decompiled with, and the sidecar's record of them.
pub(crate) struct LevelGeometryLibraries {
  /// Both libraries, where surfaces are inferred.
  pub(crate) inferred: Option<LevelInferenceLibraries>,
  /// Game materials that tell the ladders and breakables of placed library objects, where surfaces are not inferred.
  pub(crate) game_materials: Option<GameMtlFile>,
  /// Compiler shaders that name the surfaces of placed library objects, where surfaces are not inferred.
  compiler_shaders: Option<ShaderCompilerFile>,
  pub(crate) record: LevelSceneLibraries,
}

impl LevelGeometryLibraries {
  /// Reads the libraries the options need; surfaces are inferred only when `has_collision`, the level having a
  /// collision form.
  ///
  /// # Errors
  ///
  /// Returns an error when inferring lacks a library, or a library does not read.
  pub(crate) fn read(
    options: &LevelDecompileOptions,
    game_materials: Option<&LevelSourceFile>,
    compiler_shaders: Option<&LevelSourceFile>,
    has_collision: bool,
  ) -> XrfResult<Self> {
    if options.surfaces == LevelSurfaces::Infer && has_collision {
      return Self::read_inferred(game_materials, compiler_shaders);
    }

    let is_placing: bool = !options.libraries.is_empty();
    let game_materials: Option<&LevelSourceFile> = game_materials.filter(|_| is_placing);
    let compiler_shaders: Option<&LevelSourceFile> = compiler_shaders.filter(|_| is_placing);

    Ok(Self {
      inferred: None,
      record: LevelSceneLibraries {
        game_materials: game_materials.map(LevelSourceFile::get_record),
        compiler_shaders: compiler_shaders.map(LevelSourceFile::get_record),
      },
      game_materials: game_materials
        .map(|library| GameMtlFile::read_from_bytes(library.bytes.to_vec()))
        .transpose()?,
      compiler_shaders: compiler_shaders
        .map(|library| ShaderCompilerFile::read_from_bytes(library.bytes.to_vec()))
        .transpose()?,
    })
  }

  /// Returns the compiler shaders that name the surfaces of placed library objects.
  pub(crate) fn get_compiler_shaders(&self) -> Option<&ShaderCompilerFile> {
    self
      .inferred
      .as_ref()
      .map(|libraries| &libraries.compiler_shaders)
      .or(self.compiler_shaders.as_ref())
  }

  /// Reads both libraries for inferring surfaces, which needs them.
  fn read_inferred(
    game_materials: Option<&LevelSourceFile>,
    compiler_shaders: Option<&LevelSourceFile>,
  ) -> XrfResult<Self> {
    let missing = |what: &str| {
      XrfError::invalid(format!(
        "Inferring surfaces needs the {what}; name it, or dress surfaces with the editor's defaults"
      ))
    };
    let game_materials: &LevelSourceFile =
      game_materials.ok_or_else(|| missing("game material library (gamemtl.xr)"))?;
    let compiler_shaders: &LevelSourceFile =
      compiler_shaders.ok_or_else(|| missing("compiler shader library (shaders_xrlc.xr)"))?;

    Ok(Self {
      inferred: Some(LevelInferenceLibraries {
        game_materials: GameMtlFile::read_from_bytes(game_materials.bytes.to_vec())?,
        compiler_shaders: ShaderCompilerFile::read_from_bytes(compiler_shaders.bytes.to_vec())?,
      }),
      game_materials: None,
      compiler_shaders: None,
      record: LevelSceneLibraries {
        game_materials: Some(game_materials.get_record()),
        compiler_shaders: Some(compiler_shaders.get_record()),
      },
    })
  }
}
