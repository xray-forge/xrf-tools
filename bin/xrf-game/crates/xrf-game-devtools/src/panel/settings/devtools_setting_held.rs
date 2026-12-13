use crate::panel::devtools_draft::DevtoolsDraft;
use crate::panel::devtools_dragged::DevtoolsDragged;

/// What a panel's settings rows held in the last build, taken at the start of the next: the draft of the field typed
/// in and the value of the slider held, each by setting path.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsSettingHeld {
  pub editing: Option<DevtoolsDraft>,
  pub dragged: Option<DevtoolsDragged>,
}
