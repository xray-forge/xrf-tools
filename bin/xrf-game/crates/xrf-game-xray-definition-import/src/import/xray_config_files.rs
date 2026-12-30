use xrf_dialog::DialogPartners;
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_death::DeathLootConfig;
use xrf_ltx::Ltx;
use xrf_ltx_project::LtxProject;
use xrf_vfs::XrayLogicalPath;

use crate::fact::info_portion_import::InfoPortionImport;
use crate::visual::visual_user_data::VisualUserData;

/// Files that an import reads beside `system.ltx` and the spawn.
#[derive(Debug, Default)]
pub(crate) struct XrayConfigFiles {
  /// Info portions of the listed files.
  pub(crate) partners: DialogPartners,
  /// `managers\drop_manager.ltx`, which says what the dead drop; `None` for a tree without it.
  pub(crate) drops: Option<ConfigFile>,
  /// User data of the models in the meshes directory.
  pub(crate) visuals: Vec<VisualUserData>,
}

impl XrayConfigFiles {
  /// Reads the files of the tree of `project`, whose resolved `system.ltx` is `system`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has the file of drops and it does not read, or when it cannot be searched for
  /// visuals.
  pub(crate) fn read(project: &LtxProject, system: &Ltx) -> XrfResult<Self> {
    Ok(Self {
      partners: InfoPortionImport::read_listed(project.search(), system),
      drops: Self::read_drops(project)
        .map_err(|error| XrfError::invalid(format!("'{}' does not read: {error}", DeathLootConfig::FILE)))?,
      visuals: VisualUserData::read_all(project)?,
    })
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
