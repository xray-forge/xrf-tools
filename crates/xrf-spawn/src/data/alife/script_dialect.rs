/// Game whose script classes an object follows.
///
/// Clear Sky and Call of Pripyat register different script classes for some sections (`class_registrator.script`) and
/// save different fields in `se_stalker`, `se_monster`, `se_smart_terrain` and `se_actor`. The packet's spawn version
/// selects the dialect, not the opened game, because a Call of Pripyat mod can ship Clear Sky's levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptDialect {
  ClearSky,
  CallOfPripyat,
}
