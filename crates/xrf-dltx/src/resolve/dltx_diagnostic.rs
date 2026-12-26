/// Warning about something the engine does silently.
///
/// Anything the engine refuses to start on is an `Err` instead, so a diagnostic has no severity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DltxDiagnostic {
  /// Section it is about, lowercased as the engine stores it.
  pub section: String,
  /// File that caused it, when one statement is responsible.
  pub file: Option<String>,
  pub message: String,
  /// Engine behaviour on the same input, when it differs from reporting it.
  pub engine_behaviour: Option<String>,
}

impl DltxDiagnostic {
  pub(crate) fn new(section: impl Into<String>, message: impl Into<String>) -> Self {
    Self {
      engine_behaviour: None,
      file: None,
      message: message.into(),
      section: section.into(),
    }
  }

  /// Sets the engine behaviour on the same input.
  pub(crate) fn with_engine_behaviour(mut self, behaviour: impl Into<String>) -> Self {
    self.engine_behaviour = Some(behaviour.into());

    self
  }

  pub(crate) fn with_file(mut self, file: impl Into<String>) -> Self {
    self.file = Some(file.into());

    self
  }
}
