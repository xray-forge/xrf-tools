use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionDerived, SessionSnapshot};
use xrf_translation::{
  TranslationGamedataReader, TranslationProjectDescriptor, TranslationProjectMode, TranslationSourceReader,
};
use xrf_vfs::{XrayInputRecord, XrayRoots, XraySearch};

/// Reads a translation project through the shared roots and records its inputs, for an open and for a later commit.
pub struct TranslationProjectRead;

impl TranslationProjectRead {
  /// Reads a translation project through `search` in the given mode.
  ///
  /// The mode is not detected here, because the two layouts save to different files.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a logical path, or the project cannot be read.
  pub fn read(
    search: XraySearch,
    roots: &XrayRoots,
    mode: TranslationProjectMode,
    prefix: &str,
  ) -> TauriResult<SessionDerived<TranslationProjectDescriptor>> {
    let inputs: XrayInputRecord = XrayInputRecord::new();
    let search: XraySearch = search.with_recording(&inputs);
    let descriptor: TranslationProjectDescriptor = match mode {
      TranslationProjectMode::Source => TranslationSourceReader::read_in(&search, roots, prefix),
      TranslationProjectMode::Gamedata => TranslationGamedataReader::read_in(&search, roots, prefix),
    }?;

    Ok(SessionDerived::new(descriptor, inputs))
  }

  /// Reads the open project again over its roots, after a commit changed a file it read.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read`] does, or when the roots cannot be searched.
  pub fn derive(
    project: &SessionSnapshot<TranslationProjectDescriptor>,
    assets: &AssetMountState,
  ) -> TauriResult<SessionDerived<TranslationProjectDescriptor>> {
    Self::read(
      assets.search(&project.roots)?,
      &project.roots,
      project.mode,
      &project.prefix,
    )
  }
}
