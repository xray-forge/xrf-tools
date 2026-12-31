use xray_gamemtl::{GameMtlFile, GameMtlVersion};
use xrf_collections::BTreeMap;
use xrf_dialog::DialogPartners;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_game_config::ConfigFile;
use xrf_game_death::DeathLootConfig;
use xrf_ltx::Ltx;
use xrf_ltx_project::LtxProject;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::fact::info_portion_import::InfoPortionImport;
use crate::sound::xray_sound_file::XraySoundFile;
use crate::visual::visual_user_data::VisualUserData;
use crate::weapon::hud_model_motions::HudModelMotions;

/// Files that an import reads beside `system.ltx` and the spawn.
#[derive(Debug, Default)]
pub(crate) struct XrayConfigFiles {
  /// Info portions of the listed files.
  pub(crate) partners: DialogPartners,
  /// `managers\drop_manager.ltx`, which says what the dead drop; `None` for a tree without it.
  pub(crate) drops: Option<ConfigFile>,
  /// User data of the models in the meshes directory.
  pub(crate) visuals: Vec<VisualUserData>,
  /// Motions of the first-person models that the configs name.
  pub(crate) hud_motions: HudModelMotions,
  /// Sounds in the sounds directory.
  pub(crate) sounds: Vec<XraySoundFile>,
  /// Formats of the sounds that a WAV or a FLAC plays, by name, whether an Ogg is beside it or not.
  pub(crate) lossless: BTreeMap<String, XrayExtension>,
  /// Game that X-Ray takes the tree for, by its material library; `None` for a tree without one.
  pub(crate) game: Option<GameMtlVersion>,
}

impl XrayConfigFiles {
  /// Reads the files of the tree of `project`, whose resolved `system.ltx` is `system`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has the file of drops or the material library and it does not read, or when it
  /// cannot be searched for visuals or sounds.
  pub(crate) fn read(project: &LtxProject, system: &Ltx) -> XrfResult<Self> {
    Ok(Self {
      partners: InfoPortionImport::read_listed(project.search(), system),
      drops: Self::read_drops(project)
        .map_err(|error| XrfError::invalid(format!("'{}' does not read: {error}", DeathLootConfig::FILE)))?,
      visuals: VisualUserData::read_all(project)?,
      hud_motions: HudModelMotions::read_all(project, system)?,
      sounds: XraySoundFile::read_all(project)?,
      lossless: XraySoundFile::list_lossless(project)?,
      game: Self::read_game(project)
        .map_err(|error| XrfError::invalid(format!("'{}' does not read: {error}", GameMtlFile::FILE_NAME)))?,
    })
  }

  /// Returns the game of the tree's material library, by which X-Ray tells how an artefact's absorption is written
  /// (`CGameMtlLibrary::GetLibraryVersion`).
  fn read_game(project: &LtxProject) -> XrfResult<Option<GameMtlVersion>> {
    // The library is beside the configs that the project is narrowed to.
    let search: XraySearch = project.search().clone().with_prefix(GameMtlFile::FILE_NAME)?;

    if search.find(GameMtlFile::FILE_NAME)?.is_none() {
      return Ok(None);
    }

    let library: GameMtlFile = GameMtlFile::read_from_bytes(search.read(GameMtlFile::FILE_NAME)?)?;

    Ok(Some(library.get_game_version()))
  }

  fn read_drops(project: &LtxProject) -> XrfResult<Option<ConfigFile>> {
    let path: XrayLogicalPath = project.config_path(DeathLootConfig::FILE)?;

    if project.search().find(path.as_str())?.is_none() {
      return Ok(None);
    }

    project
      .read_resolution(&path)
      .map(|resolution| Some(ConfigFile::of_resolution(DeathLootConfig::FILE, resolution)))
  }
}
