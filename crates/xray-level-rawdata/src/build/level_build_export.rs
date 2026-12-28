use xray_chunk::ChunkWriter;
use xray_level::{BuildAimapFile, BuildPrjFile, LevelHomFile, LevelSomFile};
use xray_spawn::AlifeObject;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;

use crate::build::level_build_breakable_part::LevelBuildBreakablePart;
use crate::build::level_build_details::LevelBuildDetails;
use crate::build::level_build_impostor_atlas::LevelBuildImpostorAtlas;
use crate::build::level_build_stats::LevelBuildStats;
use crate::parts::level_map_conversion::LevelMapConversion;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::trees::level_tree_impostor_atlas::LevelTreeImpostorAtlas;

/// Scene exported for the level compiler: `build.prj` and the files the Build writes beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelBuildExport {
  pub project: BuildPrjFile,
  /// `level.hom`, where an object occludes the view.
  pub hom: Option<LevelHomFile>,
  /// `level.som`, where an object occludes sound.
  pub som: Option<LevelSomFile>,
  /// `level.ltx`.
  pub map: Vec<u8>,
  /// `build.details` and its atlas, where the scene holds details.
  pub details: Option<LevelBuildDetails>,
  /// `build.aimap`, where the scene holds AI map nodes.
  pub ai_map: Option<BuildAimapFile>,
  /// `level_lods.dds` and `level_lods_nm.dds`, where a multi-use object has an impostor.
  pub impostors: Option<LevelBuildImpostorAtlas>,
  /// Rigid skeletons of the breakable parts, `meshes/brkbl#<n>.ogf`.
  pub(crate) breakable_parts: Vec<LevelBuildBreakablePart>,
  /// Breakables, then ladders, which open `level.spawn`;
  /// [`LevelSceneExporter::export`](crate::parts::LevelSceneExporter::export) takes them.
  pub entities: Vec<AlifeObject>,
  /// Parts the build made no entity of, with the reasons.
  pub findings: Vec<LevelSceneFinding>,
  pub stats: LevelBuildStats,
}

impl LevelBuildExport {
  /// Every file [`Self::into_files`] can give except the breakable parts, sorted by name.
  pub const FILE_NAMES: [&'static str; 9] = [
    BuildAimapFile::FILE_NAME,
    LevelBuildDetails::FILE_NAME,
    BuildPrjFile::FILE_NAME,
    LevelBuildDetails::ATLAS_FILE_NAME,
    LevelHomFile::FILE_NAME,
    LevelMapConversion::FILE_NAME,
    LevelSomFile::FILE_NAME,
    LevelTreeImpostorAtlas::COLOR_FILE_NAME,
    LevelTreeImpostorAtlas::NORMAL_FILE_NAME,
  ];

  /// Returns the [`Self::FILE_NAMES`] that [`Self::into_files`] gives, sorted by name.
  pub fn get_file_names(&self) -> Vec<&'static str> {
    let is_present = |name: &str| match name {
      BuildAimapFile::FILE_NAME => self.ai_map.is_some(),
      LevelBuildDetails::FILE_NAME | LevelBuildDetails::ATLAS_FILE_NAME => self.details.is_some(),
      LevelHomFile::FILE_NAME => self.hom.is_some(),
      LevelSomFile::FILE_NAME => self.som.is_some(),
      LevelTreeImpostorAtlas::COLOR_FILE_NAME | LevelTreeImpostorAtlas::NORMAL_FILE_NAME => self.impostors.is_some(),
      _ => true,
    };

    Self::FILE_NAMES.into_iter().filter(|name| is_present(name)).collect()
  }

  /// Returns the paths of the breakable parts in the level's directory.
  pub fn get_part_paths(&self) -> impl Iterator<Item = &str> {
    self.breakable_parts.iter().map(|part| part.path.as_str())
  }

  /// Encodes the files, by path in the level's directory.
  ///
  /// `build.prj` and `level.ltx` are always there, the others where the export holds them.
  ///
  /// # Errors
  ///
  /// Returns an error when a file does not encode.
  pub fn into_files(self) -> XrfResult<BTreeMap<String, Vec<u8>>> {
    let encode = |write: &dyn Fn(&mut ChunkWriter) -> XrfResult| -> XrfResult<Vec<u8>> {
      let mut writer: ChunkWriter = ChunkWriter::new();

      write(&mut writer)?;

      Ok(writer.buffer)
    };
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut insert = |name: &str, bytes: Vec<u8>| files.insert(name.to_owned(), bytes);

    insert(BuildPrjFile::FILE_NAME, encode(&|writer| self.project.write(writer))?);
    insert(LevelMapConversion::FILE_NAME, self.map);

    if let Some(hom) = &self.hom {
      insert(LevelHomFile::FILE_NAME, encode(&|writer| hom.write(writer))?);
    }

    if let Some(som) = &self.som {
      insert(LevelSomFile::FILE_NAME, encode(&|writer| som.write(writer))?);
    }

    if let Some(ai_map) = &self.ai_map {
      insert(BuildAimapFile::FILE_NAME, encode(&|writer| ai_map.write(writer))?);
    }

    if let Some(details) = self.details {
      insert(
        LevelBuildDetails::FILE_NAME,
        encode(&|writer| details.file.write(writer))?,
      );
      insert(LevelBuildDetails::ATLAS_FILE_NAME, details.atlas);
    }

    if let Some(impostors) = self.impostors {
      insert(LevelTreeImpostorAtlas::COLOR_FILE_NAME, impostors.color);
      insert(LevelTreeImpostorAtlas::NORMAL_FILE_NAME, impostors.normal);
    }

    for part in &self.breakable_parts {
      insert(&part.path, part.write()?);
    }

    Ok(files)
  }
}
