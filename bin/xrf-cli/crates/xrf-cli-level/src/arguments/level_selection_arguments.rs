use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::LevelEntry;
use xrf_output::OutputOptions;
use xrf_vfs::XraySearch;

/// Flags of the levels a command takes from its roots: `--level` for each, or `--all-levels`.
pub(crate) struct LevelSelectionArguments;

impl LevelSelectionArguments {
  const LEVEL: &'static str = "level";
  const ALL_LEVELS: &'static str = "all-levels";

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::LEVEL)
          .help("Name of a level, as its directory in levels. Repeatable")
          .short('l')
          .long(Self::LEVEL)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new(Self::ALL_LEVELS)
          .help("Take every level that the roots have, except those without geometry")
          .long(Self::ALL_LEVELS)
          .action(ArgAction::SetTrue),
      )
      .group(
        ArgGroup::new("levels")
          .args([Self::LEVEL, Self::ALL_LEVELS])
          .required(true),
      )
  }

  /// Returns the levels asked for among those `search` reaches, each once: named ones in the order of their flags, or
  /// all of them by name, less those without geometry, which it warns of.
  ///
  /// # Errors
  ///
  /// Returns an error when a name is of no level or of one without geometry, or no level is left.
  pub(crate) fn select(
    matches: &ArgMatches,
    search: &XraySearch,
    output: &OutputOptions,
  ) -> XrfResult<Vec<LevelEntry>> {
    let levels: Vec<LevelEntry> = LevelEntry::list(search)?;

    if matches.get_flag(Self::ALL_LEVELS) {
      return Self::keep_drawable(levels, output);
    }

    let mut selected: Vec<LevelEntry> = Vec::new();

    for name in matches.get_many::<String>(Self::LEVEL).unwrap_or_default() {
      let level: &LevelEntry = Self::find(&levels, name)?;

      if !level.has_geometry {
        return Err(XrfError::invalid(format!(
          "Level '{}' has no geometry to map",
          level.name
        )));
      }

      if !selected.contains(level) {
        selected.push(level.clone());
      }
    }

    Ok(selected)
  }

  fn keep_drawable(levels: Vec<LevelEntry>, output: &OutputOptions) -> XrfResult<Vec<LevelEntry>> {
    let (drawable, empty): (Vec<LevelEntry>, Vec<LevelEntry>) =
      levels.into_iter().partition(|level| level.has_geometry);

    for level in empty {
      xrf_output::warning!(output, "Left out {}, which has no geometry", level.name);
    }

    if drawable.is_empty() {
      return Err(XrfError::not_found("The given roots have no levels to map"));
    }

    Ok(drawable)
  }

  /// Finds the level called `name`, without case, or lists those there are in its error.
  fn find<'a>(levels: &'a [LevelEntry], name: &str) -> XrfResult<&'a LevelEntry> {
    levels
      .iter()
      .find(|level| level.name.eq_ignore_ascii_case(name))
      .ok_or_else(|| {
        XrfError::not_found(if levels.is_empty() {
          format!("There is no level '{name}': the given roots have no levels")
        } else {
          format!(
            "There is no level '{name}'. The given roots have {}",
            levels
              .iter()
              .map(|level| level.name.as_str())
              .collect::<Vec<_>>()
              .join(", ")
          )
        })
      })
  }
}
