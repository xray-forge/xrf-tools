use xrf_game_ballistics::BlastTarget;
use xrf_game_collision::CreatureShape;
use xrf_game_objects::ObjectRegistry;

use crate::state::game_state::GameState;

impl GameState {
  /// Returns the bodies a blast wave may reach, creatures before projectiles and each in id order; empty when no
  /// explosion is queued.
  ///
  /// These are the living online creatures in the standing shape of their entity, everyone lying, the dead included, no
  /// higher than their width, and the projectiles that a blast can set off.
  pub(crate) fn find_blast_targets(&self) -> Vec<BlastTarget> {
    let objects: &ObjectRegistry = &self.world.objects;

    if self.world.stores.explosions.is_empty() {
      return Vec::new();
    }

    self
      .world
      .stores
      .movers
      .iter()
      .map(|(id, _)| (id, self.is_fallen(id)))
      .filter(|(id, is_fallen)| *is_fallen || objects.is_alive(*id))
      .filter_map(|(id, is_fallen)| {
        let shape: &CreatureShape = self
          .static_data
          .creature_shapes
          .find(&objects.get_records().get(id)?.entity)?;

        Some(BlastTarget {
          object: id,
          feet: objects.get_place(id)?.position,
          height: if is_fallen { 2.0 * shape.radius } else { shape.height },
          radius: shape.radius,
        })
      })
      .chain(self.find_projectile_blast_targets())
      .collect()
  }
}
