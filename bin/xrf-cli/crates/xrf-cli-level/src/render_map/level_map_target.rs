use clap::ArgMatches;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_level_map_renderer::LevelMapFormat;
use xrf_level_source::{LevelEntry, LevelMapArea, LevelMapDescription, LevelMapPart, LevelSource};
use xrf_renderer_contract::strip_texture_extension;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::arguments::{LevelMapOutputArguments, LevelMapRequestArguments};

/// Level to map, with what is known of its map before the level is opened.
#[derive(Debug)]
pub(crate) struct LevelMapTarget {
  pub level: String,
  pub source: LevelSource,
  /// Area to draw; `None` for the level's whole geometry.
  pub area: Option<LevelMapArea>,
  /// Name of the map's file.
  pub file: String,
}

impl LevelMapTarget {
  /// Reads where the `level.ltx` of `level` places its map, and chooses the area and the file by it.
  ///
  /// # Errors
  ///
  /// Returns an error when the config is unreadable, or places no map while its area is asked for, or the area's map is
  /// past the limit of its size.
  pub(crate) fn read(matches: &ArgMatches, level: LevelEntry, search: &XraySearch) -> XrfResult<Self> {
    let source: LevelSource = LevelSource::Asset {
      logical_path: level.logical_path,
    };
    let placement: Option<LevelMapDescription> = LevelMapPart::read_checked(&source, search)?;
    let area: Option<LevelMapArea> =
      LevelMapRequestArguments::choose_area(matches, &level.name, placement.as_ref().map(|map| map.area))?;

    if let Some(area) = &area {
      LevelMapRequestArguments::check_area(matches, &level.name, area)?;
    }

    Ok(Self {
      area,
      file: Self::get_file_name(
        &level.name,
        placement.as_ref(),
        LevelMapOutputArguments::get_format(matches),
      ),
      level: level.name,
      source,
    })
  }

  /// Returns the name of a map's file: that of the texture the level's own map shows, else `map_` and the level's name.
  pub(crate) fn get_file_name(level: &str, placement: Option<&LevelMapDescription>, format: LevelMapFormat) -> String {
    let extension: &str = format.get_extension();
    let texture: Option<XrayLogicalPath> = placement
      .and_then(|map| map.texture.as_deref())
      .and_then(|texture| XrayLogicalPath::new(strip_texture_extension(texture)).ok());

    texture.map_or_else(
      || format!("map_{level}.{extension}"),
      |texture| format!("{}.{extension}", texture.file_name()),
    )
  }

  /// Refuses levels whose maps would be written to one file, as a copied level that kept its texture's name.
  ///
  /// # Errors
  ///
  /// Returns an error that names the first two such levels and their file.
  pub(crate) fn require_own_files(targets: &[Self]) -> XrfResult {
    let mut levels: HashMap<String, &str> = HashMap::default();

    for Self { level, file, .. } in targets {
      if let Some(other) = levels.insert(file.to_lowercase(), level) {
        return Err(XrfError::invalid(format!(
          "The maps of {other} and {level} have the same file {file}, so each needs a run with its own --dest"
        )));
      }
    }

    Ok(())
  }
}
