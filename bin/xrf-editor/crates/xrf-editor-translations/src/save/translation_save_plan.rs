use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_translation::{TranslationEdit, TranslationEditor, TranslationProjectDescriptor};
use xrf_vfs::{XrayChangeSet, XrayInputKind, XrayInputRecord, XrayLogicalPath, XraySearch};

use crate::project::TranslationProjects;
use crate::save::TranslationSaveOutcome;

/// Save addressed to one state of an open project, taken before any file is written.
#[derive(Debug)]
pub struct TranslationSavePlan {
  pub project: Arc<SessionSnapshot<TranslationProjectDescriptor>>,
}

impl TranslationSavePlan {
  /// Writes `edits`, keyed by file and then language, into the project `id`: every file or none.
  ///
  /// Returns the project as the commit left it, unless its tool closed it meanwhile.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::begin`], [`Self::write`] and [`Self::settle`] do.
  pub fn save(
    projects: &TranslationProjects,
    assets: &AssetMountState,
    id: SessionId,
    edits: &HashMap<String, HashMap<String, Vec<TranslationEdit>>>,
  ) -> TauriResult<TranslationSaveOutcome> {
    let plan: Self = Self::begin(projects, id)?;
    let changes: XrayChangeSet = plan.write(assets, edits)?;

    plan.settle(projects, &changes)
  }

  /// Plans a save of the project `id`, touching no file.
  ///
  /// # Errors
  ///
  /// Returns an error when `id` has no open project.
  pub fn begin(projects: &TranslationProjects, id: SessionId) -> TauriResult<Self> {
    Ok(Self {
      project: projects.require(id)?,
    })
  }

  /// Commits `edits` to the project's files as one transaction.
  ///
  /// The commit makes every open session that read a changed file read it again, this project's included.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing written, when the project has no file `edits` names, or a file to write changed
  /// since the plan's project read it; changes to other files do not matter.
  pub fn write(
    &self,
    assets: &AssetMountState,
    edits: &HashMap<String, HashMap<String, Vec<TranslationEdit>>>,
  ) -> TauriResult<XrayChangeSet> {
    let sources: XraySearch = assets
      .search(&self.project.roots)?
      .with_optional_prefix(Some(&self.project.prefix))?;
    let written: HashSet<XrayLogicalPath> = edits
      .keys()
      .filter_map(|file| self.project.files.get(file))
      .flat_map(|file| file.sources.values())
      .filter_map(|source| XrayLogicalPath::new(&source.logical_path).ok())
      .collect();
    let expected: XrayInputRecord = self
      .project
      .inputs
      .to_filtered(|input| matches!(input.get_kind(), XrayInputKind::File(path) if written.contains(path)));

    assets.commit(&TranslationEditor::build_save_transaction(&sources, &self.project, edits)?.with_expected(&expected))
  }

  /// Returns the save's outcome after its commit: saved while the project is still open, or stale once it was closed.
  ///
  /// # Errors
  ///
  /// Returns an error when the open project could not be read again after the commit; the edits are on disk all the
  /// same.
  pub fn settle(&self, projects: &TranslationProjects, changes: &XrayChangeSet) -> TauriResult<TranslationSaveOutcome> {
    let Ok(project) = projects.require(self.project.session_id) else {
      return Ok(TranslationSaveOutcome::Stale);
    };

    if !changes.get_changes().is_empty() && project.revision < changes.get_revision() {
      return Err(String::from(
        "Saved the translations, but the project could not be read again from what the save left",
      ));
    }

    Ok(TranslationSaveOutcome::Saved { project })
  }
}
