use xrf_game_contract::ItemType;
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord};
use xrf_random::RandomStream;

use crate::loot::death_loot_plan::DeathLootPlan;
use crate::loot::death_loot_scene::DeathLootScene;
use crate::loot::drop_count::DropCount;
use crate::loot::loot_make::LootMake;
use crate::loot::loot_wear::LootWear;

/// Loot rule for a dead stalker, as xrf-engine's `DropManager` applies `drop_manager.ltx`.
///
/// Carried items are kept, worn or released by kind, and then the drops of the community are made. The draws use the
/// caller's stream in item and key order, so the loot of a death is the same for each seed. `DropManager` draws in the
/// order of Lua tables, which no run repeats.
pub struct DeathLoot;

impl DeathLoot {
  /// Least and greatest condition, in percent, that a death leaves a held weapon with
  /// (`DROPPED_WEAPON_STATE_DEGRADATION`).
  const WORN_LEAST: u64 = 40;
  const WORN_MOST: u64 = 80;

  /// Custom data section that keeps the inventory of a dead stalker unchanged (`keep_items`).
  const KEEPS_INVENTORY_SECTION: &'static str = "keep_items";

  /// Custom data section that prevents the drops of a dead stalker (`dont_spawn_loot`).
  const DROPS_NOTHING_SECTION: &'static str = "dont_spawn_loot";

  /// Returns the planned loot of the scene's body. `[keep_items]` in its custom data leaves its held items alone, and
  /// `[dont_spawn_loot]` prevents the drops of its community.
  pub fn plan(scene: &DeathLootScene<'_>, random: &mut RandomStream) -> DeathLootPlan {
    let mut plan: DeathLootPlan = DeathLootPlan::default();

    if !Self::has_custom_section(scene, Self::KEEPS_INVENTORY_SECTION) {
      Self::sort_held(scene, random, &mut plan);
    }

    if !Self::has_custom_section(scene, Self::DROPS_NOTHING_SECTION) {
      Self::make_drops(scene, random, &mut plan);
    }

    plan
  }

  /// Returns whether the custom data of the body has section `name`.
  fn has_custom_section(scene: &DeathLootScene<'_>, name: &str) -> bool {
    scene.custom_data.is_some_and(|file| file.has_section(name))
  }

  /// Keeps, wears or releases each item the body carries (`filterObjectDeathLoot`). One in a bag has a fate of its own.
  fn sort_held(scene: &DeathLootScene<'_>, random: &mut RandomStream, plan: &mut DeathLootPlan) {
    for item in scene.objects.iter_carried(scene.body) {
      let Some(record) = scene.objects.get_records().get(item) else {
        continue;
      };

      match Self::find_fate(scene, record) {
        LootFate::Kept => {}
        LootFate::Worn => plan.worn.push(LootWear {
          item,
          condition: (Self::WORN_LEAST + random.below(Self::WORN_MOST - Self::WORN_LEAST + 1)) as f32 / 100.0,
        }),
        LootFate::Released => plan.released.push(item),
      }
    }
  }

  /// Makes the drops of the body's community (`createCorpseReleaseItems`). An item that depends on held items drops
  /// only while the body still holds one of them.
  ///
  /// The count is drawn between the bounds for the level. All rounds of one ammo share one chance, and every
  /// other item has a separate chance.
  fn make_drops(scene: &DeathLootScene<'_>, random: &mut RandomStream, plan: &mut DeathLootPlan) {
    let Some(community) = scene.community else {
      return;
    };

    for drop in scene.config.get_drops(community) {
      if drop.chance <= 0.0 || !Self::is_dependency_held(scene, &plan.released, &drop.entity) {
        continue;
      }

      let Some(bounds) = scene.loot_counts.find(scene.counts_name, &drop.entity) else {
        log::debug!(
          "Death loot drops no '{}' for community '{community}': [loot_counts.{}] counts none",
          drop.entity,
          scene.counts_name
        );

        continue;
      };
      let bounds: DropCount = bounds.scale(scene.config.get_multiplier(scene.level, &drop.entity));
      // The Lua code is `math.ceil(math.random(min, max))`. LuaJIT draws it as `floor(d * (max - min + 1)) + min`.
      let drawn: f64 =
        ((random.next_f64() * f64::from(bounds.max - bounds.min + 1.0)).floor() + f64::from(bounds.min)).ceil();
      let count: u16 = drawn.clamp(0.0, f64::from(u16::MAX)) as u16;

      if count == 0 {
        continue;
      }

      if scene.config.is_ammo(&drop.entity) {
        if random.chance(drop.chance) {
          plan.made.push(LootMake::Rounds {
            entity: drop.entity.clone(),
            rounds: count,
          });
        }

        continue;
      }

      let made: u16 = (0..count).fold(0, |made, _| made + u16::from(random.chance(drop.chance)));

      if made > 0 {
        plan.made.push(LootMake::Items {
          entity: drop.entity.clone(),
          count: made,
        });
      }
    }
  }

  /// Returns whether `entity` may drop: it depends on nothing, or on an entity the body still holds
  /// (`checkItemDependentDrops`).
  fn is_dependency_held(scene: &DeathLootScene<'_>, released: &[ObjectId], entity: &EntityName) -> bool {
    let Some(dependencies) = scene.config.get_dependencies(entity) else {
      return true;
    };

    dependencies.is_empty()
      || scene.objects.iter_carried(scene.body).any(|item| {
        !released.contains(&item)
          && scene
            .objects
            .get_records()
            .get(item)
            .is_some_and(|record| dependencies.contains(&record.entity))
      })
  }

  /// Returns the effect of a death on `record` (`filterObjectDeathLoot`).
  ///
  /// `shouldFilterLootItem` keeps or releases it. Every kept weapon except a grenade is worn
  /// (`isWeapon && !isGrenade`), even one in `[keep_items]`. Ammo goes, as the drops make it again for a held weapon.
  ///
  /// The types come from definitions and not from xrf-engine's section lists, so a PDA goes unless `[keep_items]` names
  /// it, as does an item that nothing defines.
  fn find_fate(scene: &DeathLootScene<'_>, record: &ObjectRecord) -> LootFate {
    let r#type: ItemType = scene.item_types.get(&record.entity).unwrap_or(ItemType::Miscellaneous);

    match r#type {
      ItemType::Binoculars => LootFate::Released,
      ItemType::Firearm | ItemType::Launcher | ItemType::Knife | ItemType::WeaponAddon => LootFate::Worn,
      ItemType::Grenade
      | ItemType::Bolt
      | ItemType::Consumable
      | ItemType::Artefact
      | ItemType::Detector
      | ItemType::Outfit
      | ItemType::Helmet => LootFate::Kept,
      ItemType::Ammo | ItemType::Miscellaneous if scene.config.is_kept(&record.entity) => LootFate::Kept,
      ItemType::Ammo | ItemType::Miscellaneous => LootFate::Released,
    }
  }
}

/// Effect of a death on one held item.
enum LootFate {
  Kept,
  Worn,
  Released,
}
