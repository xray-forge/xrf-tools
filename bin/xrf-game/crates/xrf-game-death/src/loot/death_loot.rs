use xray_spawn::{AlifeClass, ClsId};
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_random::RandomStream;

use crate::loot::death_loot_plan::DeathLootPlan;
use crate::loot::death_loot_scene::DeathLootScene;
use crate::loot::loot_make::LootMake;
use crate::loot::loot_wear::LootWear;

/// Loot rule for a dead stalker, as xrf-engine's `DropManager` applies `drop_manager.ltx`.
///
/// Held items are kept, worn or released by kind, and then the drops of the community are made. The draws use the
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

  /// Keeps, wears or releases each item the body holds (`filterObjectDeathLoot`).
  fn sort_held(scene: &DeathLootScene<'_>, random: &mut RandomStream, plan: &mut DeathLootPlan) {
    for &item in scene.objects.get_children(scene.body) {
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
  /// The count is drawn between the bounds for the level. All rounds of an ammo section share one chance, and every
  /// other item has a separate chance.
  fn make_drops(scene: &DeathLootScene<'_>, random: &mut RandomStream, plan: &mut DeathLootPlan) {
    let Some(community) = scene.community else {
      return;
    };

    for drop in scene.config.get_drops(community) {
      if drop.chance <= 0.0 || !Self::is_dependency_held(scene, &plan.released, &drop.section) {
        continue;
      }

      let Some(bounds) = scene.config.find_count(scene.difficulty, scene.level, &drop.section) else {
        log::debug!(
          "Death loot drops no '{}' for community '{community}': difficulty {:?} counts none",
          drop.section,
          scene.difficulty
        );

        continue;
      };
      // The Lua code is `math.ceil(math.random(min, max))`. LuaJIT draws it as `floor(d * (max - min + 1)) + min`.
      let drawn: f64 =
        ((random.next_f64() * f64::from(bounds.max - bounds.min + 1.0)).floor() + f64::from(bounds.min)).ceil();
      let count: u16 = drawn.clamp(0.0, f64::from(u16::MAX)) as u16;

      if count == 0 {
        continue;
      }

      if scene.config.is_ammo(&drop.section) {
        if random.chance(drop.chance) {
          plan.made.push(LootMake::Rounds {
            section: drop.section.clone(),
            rounds: count,
          });
        }

        continue;
      }

      let made: u16 = (0..count).fold(0, |made, _| made + u16::from(random.chance(drop.chance)));

      if made > 0 {
        plan.made.push(LootMake::Items {
          section: drop.section.clone(),
          count: made,
        });
      }
    }
  }

  /// Returns whether `section` may drop: it depends on nothing, or on a section the body still holds
  /// (`checkItemDependentDrops`).
  fn is_dependency_held(scene: &DeathLootScene<'_>, released: &[ObjectId], section: &str) -> bool {
    let Some(dependencies) = scene.config.get_dependencies(section) else {
      return true;
    };

    dependencies.is_empty()
      || scene.objects.get_children(scene.body).iter().any(|item| {
        !released.contains(item)
          && scene
            .objects
            .get_records()
            .get(*item)
            .is_some_and(|record| dependencies.contains(&record.section))
      })
  }

  /// Returns the effect of a death on `record` (`filterObjectDeathLoot`).
  ///
  /// `shouldFilterLootItem` keeps or releases it. Every kept weapon except an RGD-5 or F-1 is worn
  /// (`isWeapon && !isGrenade`), even one in `[keep_items]`.
  fn find_fate(scene: &DeathLootScene<'_>, record: &ObjectRecord) -> LootFate {
    if !Self::is_kept(scene, record) {
      LootFate::Released
    } else if Self::is_weapon(record) && !matches!(record.class, ClsId::GF1S | ClsId::GRgd5S) {
      LootFate::Worn
    } else {
      LootFate::Kept
    }
  }

  /// Returns whether a death keeps `record` (`shouldFilterLootItem`).
  ///
  /// It keeps bolts, `[keep_items]` sections, artefacts, weapons and lootable items: detectors, eatables, helmets and
  /// outfits. Binoculars go, though they are of a weapon class. Everything else goes, including ammo, which the drops
  /// make again for a held weapon.
  ///
  /// The kinds come from classes and not from xrf-engine's section lists, so a PDA goes unless `[keep_items]` names it.
  fn is_kept(scene: &DeathLootScene<'_>, record: &ObjectRecord) -> bool {
    match record.class {
      ClsId::WpBinoc => false,
      ClsId::IIBolt | ClsId::SFood => true,
      _ if scene.config.is_kept(&record.section) || Self::is_weapon(record) => true,
      _ => matches!(
        AlifeClass::from_cls_id(&record.class),
        AlifeClass::CseAlifeItemArtefact
          | AlifeClass::CseAlifeItemDetector
          | AlifeClass::CseAlifeItemCustomOutfit
          | AlifeClass::CseAlifeItemHelmet
      ),
    }
  }

  /// Returns whether `record` is of a class in xrf-engine's `classIds.weapon`: firearms, knives, grenades and addons.
  fn is_weapon(record: &ObjectRecord) -> bool {
    matches!(
      record.class,
      ClsId::WpScope | ClsId::WpSilen | ClsId::WpGLaun | ClsId::GRpg7 | ClsId::GFake | ClsId::GF1S | ClsId::GRgd5S
    ) || AlifeClass::from_cls_id(&record.class).is_weapon()
  }
}

/// Effect of a death on one held item.
enum LootFate {
  Kept,
  Worn,
  Released,
}
