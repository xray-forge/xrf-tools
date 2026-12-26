use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Where a condition of a creature, its health or its stamina, has it limp, unable to run: from below one threshold
/// until above a higher one, so it cannot flicker at a boundary.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CreatureLimp {
  /// The value below which it starts.
  pub begin: f32,
  /// The value above which it may end.
  pub end: f32,
}

impl CreatureLimp {
  /// Reads the health's from the actor's condition section (`limping_health_begin`, `_end`), as
  /// `CActorCondition::LoadCondition` does for the actor alone; `None` where it lacks either, as such an actor never
  /// limps of its wounds.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    Some(Self {
      begin: section.read("limping_health_begin")?,
      end: section.read("limping_health_end")?,
    })
  }
}
