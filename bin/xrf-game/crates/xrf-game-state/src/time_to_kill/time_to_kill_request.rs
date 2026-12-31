use xrf_game_objects::EntityName;

/// Guns, target and gear to weigh the time to kill of.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TimeToKillRequest {
  /// Guns to shoot with; every gun that fires bullets when empty.
  pub weapons: Vec<EntityName>,
  /// Creature to shoot at; the game's actor when `None`.
  pub target: Option<EntityName>,
  /// Visual of the target, which protects a stalker by the clothes of its model; none when `None`.
  pub visual: Option<String>,
  /// Sets of items that the target wears, each weighed by itself. Without any, it wears nothing.
  pub worn: Vec<Vec<EntityName>>,
  /// Whether to weigh the target in nothing, and in each armour that it can wear, too.
  pub is_every_armor: bool,
  /// Zones of the body to hit; every zone when empty.
  pub zones: Vec<String>,
}
