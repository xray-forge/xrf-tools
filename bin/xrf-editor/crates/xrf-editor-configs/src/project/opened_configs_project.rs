use std::sync::Arc;

use xrf_dltx::DltxDialect;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionDerived, SessionSnapshot};
use xrf_fs::format_path;
use xrf_ltx::LtxDocumentSource;
use xrf_ltx_inspect::{LtxInventory, LtxInventoryReader};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{XrayInputRecord, XrayRoots, XraySearch};

use crate::project::{ConfigsProject, ConfigsProjectDescriptor};

/// Reads a configs project over the shared asset roots and records its inputs, for an open and for a later commit.
pub(crate) struct OpenedConfigsProject;

impl OpenedConfigsProject {
  /// Assembles the project over `search`, recording what it reads, and lists its configs.
  ///
  /// # Errors
  ///
  /// Returns an error when the project cannot be assembled or a listed config cannot be read.
  pub(crate) fn read(
    search: &XraySearch,
    roots: XrayRoots,
    prefix: Option<String>,
    is_dltx: bool,
  ) -> TauriResult<SessionDerived<ConfigsProject>> {
    let inputs: XrayInputRecord = XrayInputRecord::new();
    let options: LtxProjectOptions = LtxProjectOptions {
      dialect: DltxDialect::select(is_dltx),
      is_caching_resolutions: true,
      is_with_schemes_check: true,
      is_strict_check: false,
    };
    let project: LtxProject = LtxProject::open_at_search_opt(
      roots.describe(),
      &search.clone().with_recording(&inputs),
      prefix.as_deref(),
      options,
    )?;
    let inventory: LtxInventory = {
      let source = project.document_source();

      LtxInventoryReader::new(&project, &source as &dyn LtxDocumentSource).read()?
    };
    let descriptor: Arc<ConfigsProjectDescriptor> = Arc::new(ConfigsProjectDescriptor {
      declared_schemes: project
        .ltx_scheme_declarations
        .keys()
        .map(String::from)
        .collect::<Vec<String>>(),
      inventory,
      is_dltx,
      prefix,
      root: format_path(&project.root).to_string(),
      roots,
    });

    Ok(SessionDerived::new(ConfigsProject::new(project, descriptor), inputs))
  }

  /// Reads the open project again over its roots, after a commit changed a config it read.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::read`] does, or when the roots cannot be searched.
  pub(crate) fn derive(
    current: &SessionSnapshot<ConfigsProject>,
    assets: &AssetMountState,
  ) -> TauriResult<SessionDerived<ConfigsProject>> {
    let descriptor: &ConfigsProjectDescriptor = &current.descriptor;

    Self::read(
      &assets.search(&descriptor.roots)?,
      descriptor.roots.clone(),
      descriptor.prefix.clone(),
      descriptor.is_dltx,
    )
  }
}
