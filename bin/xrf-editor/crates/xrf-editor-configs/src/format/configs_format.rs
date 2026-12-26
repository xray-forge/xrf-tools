use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_error::XrfError;
use xrf_ltx_project::{LtxFormatOptions, LtxProject, LtxProjectFormatResult};
use xrf_vfs::{XrayRoots, XraySearch, XrayTransaction};

/// Formats the configs of a set of roots, or checks that they are formatted.
pub(crate) struct ConfigsFormat;

impl ConfigsFormat {
  /// Formats the configs of `roots` below `prefix` and commits every rewrite as one change of the shared snapshot.
  ///
  /// The configs are read through a fresh mount, so one created outside the editor is formatted too.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing written, when the roots cannot be mounted, a config is archived, cannot be read or
  /// does not parse, or the commit fails.
  pub(crate) fn format(
    assets: &AssetMountState,
    roots: &XrayRoots,
    prefix: Option<&str>,
    options: LtxFormatOptions,
  ) -> TauriResult<LtxProjectFormatResult> {
    // The roots are opened in the shared snapshot too, so every rewrite lands in a mount it has.
    let search: XraySearch = assets.search_fresh(roots)?;
    let project: LtxProject = LtxProject::open_at_roots_opt(roots, prefix, Default::default())?;

    project
      .format_all_files_with(options, |rewrites| {
        let transaction: XrayTransaction = rewrites
          .into_iter()
          .fold(XrayTransaction::new(&search), |transaction, (file, bytes)| {
            transaction.with_file_write(file, bytes)
          });

        assets.commit(&transaction).map(drop).map_err(XrfError::invalid)
      })
      .map_err(String::from)
  }

  /// Reports which configs of `roots` below `prefix` are not formatted, writing nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, or a config cannot be read or does not parse.
  pub(crate) fn check(
    roots: &XrayRoots,
    prefix: Option<&str>,
    options: LtxFormatOptions,
  ) -> TauriResult<LtxProjectFormatResult> {
    LtxProject::open_at_roots_opt(roots, prefix, Default::default())
      .and_then(|project| project.check_format_all_files_opt(options))
      .map_err(String::from)
  }
}
