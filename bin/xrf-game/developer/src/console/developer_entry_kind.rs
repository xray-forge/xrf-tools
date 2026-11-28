use log::Level;

/// What an entry of the console is: a log record, with its level and the target that logged it; a line entered, echoed;
/// a line's answer; or a line's failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeveloperEntryKind {
  Log { level: Level, target: String },
  Echo,
  Answer,
  Failure,
}
