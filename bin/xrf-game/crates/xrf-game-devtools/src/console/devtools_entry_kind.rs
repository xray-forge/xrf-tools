use log::Level;

/// Console entry kind: a log record, an echoed line with who ran it (`None` for the drawer's own field), an answer, or
/// a failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DevtoolsEntryKind {
  Log { level: Level, target: String },
  Echo { by: Option<String> },
  Answer,
  Failure,
}
