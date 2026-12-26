use std::sync::Arc;

use xrf_dialog::{DialogProject, DialogProjectDescriptor};

/// Opened dialogs project with its description, made once so that a restore does not describe every dialog again.
pub struct OpenedDialogProject {
  pub project: DialogProject,
  pub descriptor: Arc<DialogProjectDescriptor>,
}

impl OpenedDialogProject {
  /// Creates the opened project and describes it.
  pub fn new(project: DialogProject) -> Self {
    let descriptor: Arc<DialogProjectDescriptor> = Arc::new(project.describe());

    Self { project, descriptor }
  }

  /// Returns the description made at the open.
  pub fn describe(&self) -> Arc<DialogProjectDescriptor> {
    Arc::clone(&self.descriptor)
  }
}
