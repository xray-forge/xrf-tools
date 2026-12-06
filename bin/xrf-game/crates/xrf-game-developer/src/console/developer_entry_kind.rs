use log::Level;

/// Console entry kind: a log record with level and target, an echoed entered line, an answer, or a failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeveloperEntryKind {
  Log { level: Level, target: String },
  Echo,
  Answer,
  Failure,
}
