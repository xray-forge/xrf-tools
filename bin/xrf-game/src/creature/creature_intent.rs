use xrf_game_combat::ShotAim;
use xrf_game_movement::{MovementHeading, MovementInputState};
use xrf_game_objects::{ObjectId, StateDigest, StateHasher};
use xrf_game_weapons::WeaponCommand;

/// What a creature's controller asks its body, as Unreal's `AController` drives a `APawn` through its input and
/// control rotation: the movement keys held, the heading to face, where to aim its firearm, and the firearm commands
/// and item uses given since the last tick. The player's input writes the player's row and AI controllers write theirs, and the
/// body's systems read each the same way, so the player is one creature among others.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureIntent {
  /// The movement keys held, which a body's step may let go of, as an exhausted sprint stops.
  pub input: MovementInputState,
  /// Where the body faces, before any kick its view took.
  pub heading: MovementHeading,
  /// Where its firearm aims, `None` along its eye where it has one.
  pub aim: Option<ShotAim>,
  /// Firearm commands given since the last tick, taken in order by the next.
  pub weapon: Vec<WeaponCommand>,
  /// Items it holds to use, taken in order by the next tick.
  pub uses: Vec<ObjectId>,
}

impl StateDigest for CreatureIntent {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      input,
      heading,
      aim,
      weapon,
      uses,
    } = self;

    input.digest(hasher);
    heading.digest(hasher);
    aim.map(|aim| (aim.origin, aim.direction)).digest(hasher);
    weapon.digest(hasher);
    uses.digest(hasher);
  }
}
