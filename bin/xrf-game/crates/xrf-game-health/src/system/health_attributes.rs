use xrf_collections::BTreeMap;
use xrf_game_attributes::{AttributeId, AttributeRegistry, AttributeValues, CreatureAttributes};
use xrf_game_contract::Hit;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};

use crate::hit::creature_harm::CreatureHarm;
use crate::system::condition_change::ConditionChange;
use crate::system::health::Health;

impl Health<'_> {
  /// Changes the attributes of each creature still alive that its condition and its hits change (`UpdateRadiation`,
  /// `ConditionHit`, `m_fRadiation`).
  ///
  /// The radiation of `condition_changes` comes first. What `harms` add is then added, within the range of each
  /// attribute.
  pub(crate) fn change_attributes(
    registry: &AttributeRegistry,
    attributes: &mut Store<CreatureAttributes, Online>,
    condition_changes: &[ConditionChange],
    harms: &[(&Hit, CreatureHarm)],
    objects: &ObjectRegistry,
    tick: u64,
  ) {
    let mut changes: BTreeMap<(ObjectId, AttributeId), f32> = BTreeMap::new();

    for ConditionChange {
      creature, radiation, ..
    } in condition_changes
    {
      if *radiation != 0.0 && objects.is_alive(*creature) {
        *changes.entry((*creature, AttributeId::RADIATION)).or_default() += radiation;
      }
    }

    for (hit, harm) in harms {
      if let Some((attribute, amount)) = harm.filled
        && amount > 0.0
        && objects.is_alive(hit.target)
      {
        *changes.entry((hit.target, attribute)).or_default() += amount;
      }
    }

    for ((id, attribute), change) in changes {
      if !AttributeValues::new(registry, attributes.get(id)).is_base_changed_by(attribute, change) {
        continue;
      }

      if !attributes.contains(id) {
        attributes.insert(id, CreatureAttributes::default(), tick);
      }

      if let Some(mut row) = attributes.get_mut(id, tick) {
        row.change_base(attribute, change, registry);
      }
    }
  }
}
