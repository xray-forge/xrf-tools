use crate::panel::developer_answer_age::DeveloperAnswerAge;

/// What the inspector shows, as the game fills it: how fresh its read of the object is, what the last pick on the view
/// met, why no object shows or that the one shown is gone, and the object's lines by section. Plain data, no egui type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeveloperInspector {
  /// How fresh the object's read is; none while nothing is inspected.
  pub answer: Option<DeveloperAnswerAge>,
  /// What the last pick on the view met, none before the first.
  pub picked: Option<String>,
  /// Why no object shows, or that the one shown last is gone; none while one shows.
  pub absent: Option<String>,
  /// Who it is: its id and name, section and class, its ids and how it switches.
  pub object: Vec<String>,
  /// Where it stands: its position and angles, its level and graph vertices.
  pub place: Vec<String>,
  /// What holds it and what it holds, its squad or its members, its smart terrain.
  pub relations: Vec<String>,
  /// Whether and when A-Life updates it offline.
  pub schedule: Vec<String>,
  /// What the concern tables hold of it: a creature's health, a trader's character, an ammo box's rounds.
  pub concerns: Vec<String>,
}
