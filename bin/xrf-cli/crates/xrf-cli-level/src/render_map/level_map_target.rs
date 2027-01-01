use clap::ArgMatches;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::{LevelEntry, LevelMapArea, LevelMapDescription, LevelMapPart, LevelSource};
use xrf_vfs::XraySearch;

use crate::arguments::LevelMapRequestArguments;
use crate::render_map::level_map_files::LevelMapFiles;

/// Level to map, with what is known of its map before the level is opened.
#[derive(Debug)]
pub(crate) struct LevelMapTarget {
  pub level: String,
  pub source: LevelSource,
  /// Area to draw; `None` for the level's whole geometry.
  pub area: Option<LevelMapArea>,
  pub files: LevelMapFiles,
}

impl LevelMapTarget {
  /// Reads where the `level.ltx` of `level` places its map, and chooses the area and the files by it.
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
      files: LevelMapFiles::of(matches, &level.name, placement.as_ref()),
      level: level.name,
      source,
    })
  }

  /// Refuses levels whose maps would be written to one file, as a copied level that kept its texture's name.
  ///
  /// # Errors
  ///
  /// Returns an error that names the first two such levels and their file.
  pub(crate) fn require_own_files(targets: &[Self]) -> XrfResult {
    let mut levels: HashMap<String, &str> = HashMap::default();

    for Self { level, files, .. } in targets {
      if let Some(other) = levels.insert(files.map.to_lowercase(), level) {
        return Err(XrfError::invalid(format!(
          "The maps of {other} and {level} have the same file {}, so each needs a run with its own --dest",
          files.map
        )));
      }
    }

    Ok(())
  }
}
