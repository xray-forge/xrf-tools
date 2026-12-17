use xrf_game_config::ConfigReader;

/// The health the actor limps at, unable to run, as `CActorCondition::LoadCondition` reads it for the actor alone: on
/// below one threshold and off only above a higher one, so it cannot flicker at a boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureLimp {
  /// Health below which it starts (`limping_health_begin`).
  pub begin: f32,
  /// Health above which it ends (`limping_health_end`).
  pub end: f32,
}

impl CreatureLimp {
  /// Reads the actor's condition section; `None` where it lacks either threshold, as such an actor never limps.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    Some(Self {
      begin: section.read("limping_health_begin")?,
      end: section.read("limping_health_end")?,
    })
  }
}
