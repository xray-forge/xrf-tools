use std::fmt;
use std::path::PathBuf;

use clap::ArgMatches;
use xrf_fs::format_path;
use xrf_level_source::LevelMapDescription;
use xrf_renderer_contract::strip_texture_extension;
use xrf_vfs::XrayLogicalPath;

use crate::arguments::{LevelMapAnnotationArguments, LevelMapOutputArguments};

/// Files a run writes for one level: the map and, unless they are drawn into it, its annotations.
#[derive(Clone, Debug)]
pub(crate) struct LevelMapFiles {
  pub directory: PathBuf,
  /// Name of the map's file.
  pub map: String,
  /// Name of the annotations' SVG; `None` when there are none, or they are drawn into the map.
  pub annotations: Option<String>,
}

impl LevelMapFiles {
  /// Names the files of `level` after the texture its own map shows at `placement`, else `map_` and the level's name.
  pub(crate) fn of(matches: &ArgMatches, level: &str, placement: Option<&LevelMapDescription>) -> Self {
    let texture: Option<XrayLogicalPath> = placement
      .and_then(|map| map.texture.as_deref())
      .and_then(|texture| XrayLogicalPath::new(strip_texture_extension(texture)).ok());
    let stem: String = texture.map_or_else(|| format!("map_{level}"), |texture| texture.file_name().to_string());

    Self {
      directory: LevelMapOutputArguments::get_directory(matches).to_path_buf(),
      map: format!(
        "{stem}.{}",
        LevelMapOutputArguments::get_format(matches).get_extension()
      ),
      annotations: LevelMapAnnotationArguments::is_beside(matches).then(|| format!("{stem}.svg")),
    }
  }

  /// Returns the names of the files, which are below the directory.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &str> {
    [Some(self.map.as_str()), self.annotations.as_deref()]
      .into_iter()
      .flatten()
  }

  pub(crate) fn get_map_path(&self) -> PathBuf {
    self.directory.join(&self.map)
  }

  pub(crate) fn get_annotations_path(&self) -> Option<PathBuf> {
    self.annotations.as_ref().map(|name| self.directory.join(name))
  }
}

impl fmt::Display for LevelMapFiles {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}", format_path(&self.get_map_path()))?;

    if let Some(annotations) = self.get_annotations_path() {
      write!(formatter, " and {}", format_path(&annotations))?;
    }

    Ok(())
  }
}
