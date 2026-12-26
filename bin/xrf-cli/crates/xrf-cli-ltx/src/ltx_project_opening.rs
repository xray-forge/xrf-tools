use std::path::Path;

use clap::ArgMatches;
use xrf_cli_core::arguments::LtxDialectArgument;
use xrf_cli_core::terminal::MountDescription;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_output::OutputOptions;

use crate::ltx_installation::LtxInstallation;

/// Opens the LTX project of a command, from a directory or an installation.
///
/// Shared by the reading commands and `ltx verify`, so they agree on the files of a tree, archived configs included.
pub(crate) struct LtxProjectOpening;

impl LtxProjectOpening {
  /// Opens the project at `path` with the dialect the arguments select.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a directory, an installation cannot be mounted, or the project cannot be
  /// assembled.
  pub(crate) fn open(path: &Path, matches: &ArgMatches, output: &OutputOptions) -> XrfResult<LtxProject> {
    if !path.is_dir() {
      return Err(XrfError::invalid("Expected the input to be a configs root directory"));
    }

    let options: LtxProjectOptions = LtxProjectOptions {
      // A command reads each root once and exits, so caching would only hold memory.
      is_caching_resolutions: false,
      dialect: LtxDialectArgument::of(matches),
      is_with_schemes_check: true,
      is_strict_check: true,
    };

    match LtxInstallation::mount(path)? {
      Some(search) => {
        let project: LtxProject = LtxProject::open_at_search_opt(path, &search, None, options)?;

        Self::report_sources(&project, output);

        Ok(project)
      }
      None => LtxProject::open_at_path_opt(path, options),
    }
  }

  /// Prints the sources of an installation, since most of its configs come from archive volumes.
  fn report_sources(project: &LtxProject, output: &OutputOptions) {
    for mount in project.search().get_vfs().get_mounts() {
      xrf_output::info!(output, "Source: {}", MountDescription::describe(mount));
    }
  }
}
