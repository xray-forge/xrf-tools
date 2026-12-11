use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_gamemtl::GameMtlFile;
use xrf_object_rawdata::ProvenanceSidecar;
use xrf_shaders::ShaderCompilerFile;

use crate::provenance::level_scene_libraries::LevelSceneLibraries;
use crate::provenance::level_scene_source::LevelSceneSource;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::steps::level_inference_libraries::LevelInferenceLibraries;
use crate::surfaces::level_surfaces::LevelSurfaces;

/// The game material and compiler shader libraries a level's geometry is decompiled with, and the sidecar's record of
/// each read, whatever dresses the surfaces.
pub(crate) struct LevelGeometryLibraries {
  /// Both, where the surfaces are inferred from them; they then also tell the placed library objects apart.
  pub(crate) inferred: Option<LevelInferenceLibraries>,
  /// Where the surfaces are not inferred and library roots are named: the game materials telling the placed objects'
  /// ladders and breakables, and the compiler shaders naming their surfaces, each where the options name it.
  pub(crate) game_materials: Option<GameMtlFile>,
  compiler_shaders: Option<ShaderCompilerFile>,
  pub(crate) record: LevelSceneLibraries,
}

impl LevelGeometryLibraries {
  /// The libraries `options` name that the geometry of a level reads, `has_collision` saying whether it holds the
  /// collision form inferring surfaces needs.
  ///
  /// # Errors
  ///
  /// Returns an error when inferring surfaces lacks a library it needs, or a library named does not read.
  pub(crate) fn read(options: &LevelDecompileOptions, has_collision: bool) -> XrfResult<Self> {
    if options.surfaces == LevelSurfaces::Infer && has_collision {
      return Self::read_inferred(options);
    }

    let is_placing: bool = !options.libraries.is_empty();
    let mut record: LevelSceneLibraries = LevelSceneLibraries::default();
    let game_materials: Option<GameMtlFile> = match (&options.game_materials, is_placing) {
      (Some(path), true) => {
        let bytes: Vec<u8> = Self::read_library(path, &mut record.game_materials)?;

        Some(GameMtlFile::read_from_bytes(bytes)?)
      }
      _ => None,
    };
    let compiler_shaders: Option<ShaderCompilerFile> = match (&options.compiler_shaders, is_placing) {
      (Some(path), true) => {
        let bytes: Vec<u8> = Self::read_library(path, &mut record.compiler_shaders)?;

        Some(ShaderCompilerFile::read_from_bytes(bytes)?)
      }
      _ => None,
    };

    Ok(Self {
      inferred: None,
      game_materials,
      compiler_shaders,
      record,
    })
  }

  /// The compiler shaders the placed library objects' surfaces are named from: the inference's, else those named.
  pub(crate) fn get_compiler_shaders(&self) -> Option<&ShaderCompilerFile> {
    self
      .inferred
      .as_ref()
      .map(|libraries| &libraries.compiler_shaders)
      .or(self.compiler_shaders.as_ref())
  }

  /// What dresses the surfaces beside the library's pairings: the game material and compiler shader libraries the
  /// options name, both needed.
  fn read_inferred(options: &LevelDecompileOptions) -> XrfResult<Self> {
    let read = |path: Option<&PathBuf>, what: &str, record: &mut Option<LevelSceneSource>| {
      let path: &PathBuf = path.ok_or_else(|| {
        XrfError::invalid(format!(
          "Inferring surfaces needs the {what}; name it, or dress surfaces with the editor's defaults"
        ))
      })?;

      Self::read_library(path, record)
    };
    let mut record: LevelSceneLibraries = LevelSceneLibraries::default();
    let game_materials: Vec<u8> = read(
      options.game_materials.as_ref(),
      "game material library (gamemtl.xr)",
      &mut record.game_materials,
    )?;
    let compiler_shaders: Vec<u8> = read(
      options.compiler_shaders.as_ref(),
      "compiler shader library (shaders_xrlc.xr)",
      &mut record.compiler_shaders,
    )?;

    Ok(Self {
      inferred: Some(LevelInferenceLibraries {
        game_materials: GameMtlFile::read_from_bytes(game_materials)?,
        compiler_shaders: ShaderCompilerFile::read_from_bytes(compiler_shaders)?,
      }),
      game_materials: None,
      compiler_shaders: None,
      record,
    })
  }

  /// A library file's bytes, `record` set to its name and hash for the sidecar.
  fn read_library(path: &Path, record: &mut Option<LevelSceneSource>) -> XrfResult<Vec<u8>> {
    let bytes: Vec<u8> = std::fs::read(path)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(path)), error.kind()))?;

    *record = Some(LevelSceneSource {
      file: ProvenanceSidecar::format_source_name(path),
      sha256: ProvenanceSidecar::get_sha256_hex(&bytes),
    });

    Ok(bytes)
  }
}
