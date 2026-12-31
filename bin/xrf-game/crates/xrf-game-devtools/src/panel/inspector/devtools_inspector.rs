use crate::panel::devtools_answer_age::DevtoolsAnswerAge;

/// Data of the inspector panel, which the game fills: the read's age, the last pick, and the object's lines by section.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsInspector {
  /// Age of the read; `None` while nothing is inspected.
  pub answer: Option<DevtoolsAnswerAge>,
  /// Result of the last view pick, if any.
  pub picked: Option<String>,
  /// Reason no object shows, or a note that the last one is gone; `None` while one shows.
  pub absent: Option<String>,
  /// Identity: id, name, entity, ids and switching.
  pub object: Vec<String>,
  /// Placement: position, angles, level and graph vertices.
  pub place: Vec<String>,
  /// Relations: holder, held objects, squad or members, and smart terrain.
  pub relations: Vec<String>,
  /// Offline updates by A-Life: whether they happen, and when.
  pub schedule: Vec<String>,
  /// Concern table data: creature health, trader character, ammo rounds.
  pub concerns: Vec<String>,
  /// Values that weigh a creature's hits: condition, last chance, rank, immunities and armour. Empty for other objects.
  pub health: Vec<String>,
  /// Last hits a creature took, newest first, each with the power after every stage; empty when none is kept.
  pub hits: Vec<String>,
  /// Ways a weapon attacks, each with the values of its next shot or strike and what makes them so; empty for other
  /// objects.
  pub weapon: Vec<String>,
  /// Flight of a projectile: its speed, its owner and what ends it; empty for other objects.
  pub projectile: Vec<String>,
  /// Fall of a loose item: how fast it moves and turns; empty for other objects.
  pub fall: Vec<String>,
  /// Effects on a creature, each with its cause, time left and modifiers; empty when there are none.
  pub effects: Vec<String>,
  /// Items a creature wears, each with what it changes; empty when it wears none.
  pub worn: Vec<String>,
  /// Attributes of a creature, each with what modifies it; empty for other objects and offline.
  pub attributes: Vec<String>,
  /// Memories of a creature, newest first; empty for an object without memory.
  pub memory: Vec<String>,
}
