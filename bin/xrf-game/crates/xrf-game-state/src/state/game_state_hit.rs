use xrf_collections::OrderedMap;
use xrf_game_contract::{Hit, HitRequest};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::state::game_state::GameState;

impl GameState {
  /// Takes the hits that creatures were asked to take, by creature in id order.
  pub(crate) fn take_asked_hits(&mut self, tick: u64) -> Vec<Hit> {
    let asked: OrderedMap<ObjectId, Vec<HitRequest>> = self.world.stores.take_requests(tick, |row| {
      (!row.hits.is_empty()).then(|| std::mem::take(&mut row.hits))
    });

    asked
      .into_iter()
      .flat_map(|(target, requests)| requests.into_iter().map(move |request| (target, request)))
      .map(|(target, request)| Hit {
        target,
        owner: request.owner,
        weapon: None,
        bone: request.bone,
        damage_type: request.damage_type,
        power: request.power,
        armor_piercing: request.armor_piercing,
        direction: Vec3::ZERO,
        impulse: 0.0,
      })
      .collect()
  }
}
