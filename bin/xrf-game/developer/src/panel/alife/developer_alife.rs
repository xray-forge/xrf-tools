use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::table::developer_table::DeveloperTable;

/// What the A-Life panel shows, as the game fills it from its last read: how fresh it is, where A-Life stands, what
/// its last update did, and the online objects and the squads nearest the player. Plain data, no egui type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeveloperAlife {
  pub answer: DeveloperAnswerAge,
  /// Where A-Life stands, a line each: its counts and its distances.
  pub status: Vec<String>,
  /// What its last update did, a line each: the switch's sweep and the schedule, with the tick each ran at.
  pub update: Vec<String>,
  /// Why the lists hold nothing where they could not be read, shown in their place; none where they were.
  pub unmeasured: Option<String>,
  pub objects: DeveloperTable,
  pub squads: DeveloperTable,
}
