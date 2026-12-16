use crate::panel::devtools_answer_age::DevtoolsAnswerAge;

/// Inspector data filled by the game: read freshness, last pick result, absence reason, and object lines by section.
/// Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsInspector {
  /// Read freshness; `None` while nothing is inspected.
  pub answer: Option<DevtoolsAnswerAge>,
  /// Result of the last view pick, if any.
  pub picked: Option<String>,
  /// Reason no object shows, or that the last one is gone; `None` while one shows.
  pub absent: Option<String>,
  /// Identity: id, name, section, class, ids and switching.
  pub object: Vec<String>,
  /// Placement: position, angles, level and graph vertices.
  pub place: Vec<String>,
  /// Relations: holder, held objects, squad or members, and smart terrain.
  pub relations: Vec<String>,
  /// Whether and when A-Life updates it offline.
  pub schedule: Vec<String>,
  /// Concern table data: creature health, trader character, ammo rounds.
  pub concerns: Vec<String>,
  /// What weighs a creature's hits: condition, last chance, rank, immunities and armour; empty for a non-creature.
  pub health: Vec<String>,
  /// What a creature remembers, the newest first; empty for an object with no memory.
  pub memory: Vec<String>,
}
