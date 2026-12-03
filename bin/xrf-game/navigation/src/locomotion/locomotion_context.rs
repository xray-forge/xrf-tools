use xrf_game_objects::ObjectRegistry;

/// Per-step locomotion context: the object registry, whose places it moves.
pub struct LocomotionContext<'a> {
  pub objects: &'a mut ObjectRegistry,
}
