use xrf_game_objects::EntityName;
use xrf_game_weapons::WeaponConfig;

/// One gun with one of its rounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TimeToKillRound<'a> {
  pub(crate) weapon: &'a EntityName,
  pub(crate) config: &'a WeaponConfig,
  pub(crate) ammo: &'a EntityName,
  /// Bullets of one shot.
  pub(crate) pellets: u32,
  /// Index of its bullet among the distinct ones.
  pub(crate) bullet: usize,
}
