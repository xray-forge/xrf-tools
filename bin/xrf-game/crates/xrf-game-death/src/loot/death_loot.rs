use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_random::RandomStream;
use xrf_spawn::{AlifeClass, ClsId};

use crate::loot::death_loot_plan::DeathLootPlan;
use crate::loot::death_loot_scene::DeathLootScene;
use crate::loot::loot_make::LootMake;
use crate::loot::loot_wear::LootWear;

/// Death loot's rule, as xrf-engine's `DropManager` applies `drop_manager.ltx` when a stalker dies: what the body held
/// is kept, worn or released by kind, then its community's drops are made beside it. Draws come from the stream the
/// caller hands in, so a death's loot is stable per seed; `DropManager`'s draws follow Lua's table order, which no run
/// repeats, while these follow item and key order.
pub struct DeathLoot;

impl DeathLoot {
  /// Least and most condition, in percent, a death leaves a held weapon at (`DROPPED_WEAPON_STATE_DEGRADATION`).
  const WORN_LEAST: u64 = 40;
  const WORN_MOST: u64 = 80;

  /// Custom data section keeping a dead stalker's inventory as it was (`keep_items`).
  const KEEPS_INVENTORY_SECTION: &'static str = "keep_items";

  /// Custom data section dropping nothing beside a dead stalker (`dont_spawn_loot`).
  const DROPS_NOTHING_SECTION: &'static str = "dont_spawn_loot";

  /// Plans the loot of `scene`'s body: its held items sorted unless its custom data holds `[keep_items]`, its
  /// community's drops made unless it holds `[dont_spawn_loot]`.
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

  /// Whether the body's custom data holds section `name`; a body without custom data holds none.
  fn has_custom_section(scene: &DeathLootScene<'_>, name: &str) -> bool {
    scene.custom_data.is_some_and(|file| file.has_section(name))
  }

  /// Keeps, wears or releases each item the body holds, as `filterObjectDeathLoot` does.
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

  /// Makes each drop of the body's community whose held item it depends on is still held, as
  /// `createCorpseReleaseItems` does: a count drawn between the level's bounds, then ammo in one chance for all its
  /// rounds and other items each in a chance of its own.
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
      // `math.ceil(math.random(min, max))`: LuaJIT's two-bound draw is `floor(d * (max - min + 1)) + min`.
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

  /// Whether `section` drops as `checkItemDependentDrops` lets it: an item depending on nothing, or on a section the
  /// body still holds.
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

  /// What a death does to `record`, as `filterObjectDeathLoot` decides: `shouldFilterLootItem` keeps or releases it,
  /// then every weapon it keeps but an RGD-5 or F-1 wears (`isWeapon && !isGrenade`), a `[keep_items]` one too.
  fn find_fate(scene: &DeathLootScene<'_>, record: &ObjectRecord) -> LootFate {
    if !Self::is_kept(scene, record) {
      LootFate::Released
    } else if Self::is_weapon(record) && !matches!(record.class, ClsId::GF1S | ClsId::GRgd5S) {
      LootFate::Worn
    } else {
      LootFate::Kept
    }
  }

  /// Whether a death keeps `record`, as `shouldFilterLootItem` does not filter it: binoculars go though they are a
  /// weapon's class; a bolt, a `[keep_items]` section, an artefact, a weapon and a lootable item stay (detectors,
  /// eatables, helmets and outfits); anything else goes, ammo included, which the drops make again for a held weapon.
  /// Kinds come from classes, never from xrf-engine's section lists, so a PDA goes unless `[keep_items]` names it.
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

  /// Whether `record` is of the classes xrf-engine's `classIds.weapon` holds: firearms, knives, grenades and the
  /// addons.
  fn is_weapon(record: &ObjectRecord) -> bool {
    matches!(
      record.class,
      ClsId::WpScope | ClsId::WpSilen | ClsId::WpGLaun | ClsId::GRpg7 | ClsId::GFake | ClsId::GF1S | ClsId::GRgd5S
    ) || AlifeClass::from_cls_id(&record.class).is_weapon()
  }
}

/// What a death does to one held item.
enum LootFate {
  Kept,
  Worn,
  Released,
}
