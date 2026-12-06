use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_hooks::HookRegistry;
use xrf_game_inventory::{Inventory, InventoryConfig, ItemConfig, ItemConfigs};
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectWeapon};
use xrf_game_sound::SoundCue;
use xrf_game_world::RandomStreams;
use xrf_spawn::ClsId;

use crate::event::view_kick::ViewKick;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::event::weapon_shot::WeaponShot;
use crate::hooks::weapon_hooks::{WeaponHooks, WeaponMisfireModifier};
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_hand::WeaponHand;
use crate::system::weapon_shooter::WeaponShooter;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;
use crate::tests::fixtures::{AP, BUCK, FMJ, PUMP, RIFLE, configs};

/// The actor on level 0 with an inventory, stepping the weapons system 10 ms at a time.
pub(crate) struct Scene {
  pub(crate) weapons: Weapons,
  pub(crate) objects: ObjectRegistry,
  pub(crate) inventory: Inventory,
  random: RandomStreams,
  hooks: HookRegistry,
  events: Vec<WeaponEvent>,
  cues: Vec<SoundCue>,
  shots: Vec<WeaponShot>,
  kicks: Vec<ViewKick>,
  /// How the player moves, as each step reads it.
  pub(crate) shooter: WeaponShooter,
  pub(crate) player: ObjectId,
  time: LoopTime,
}

impl Scene {
  const STEP: Duration = Duration::from_millis(10);

  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = objects
      .create(
        ObjectRecord {
          section: String::from("actor"),
          name: String::from("actor"),
          class: ClsId::SActor,
          position: Default::default(),
          direction: Default::default(),
          game_vertex: Some(0),
          level_vertex: Some(0),
          story_id: None,
          spawn_id: ObjectRecord::NO_SPAWN_ID,
          switching: ObjectSwitching::ByDistance,
        },
        Some(0),
      )
      .expect("created");

    // Online as the game's player is, so what it is given takes its place at once.
    objects.bring_online(player, 0);

    Self {
      weapons: Weapons::new(Arc::new(configs())),
      objects,
      inventory: Inventory::new(InventoryConfig::default(), Self::items()),
      random: RandomStreams::new(7),
      hooks: WeaponHooks::of_defaults().expect("registered"),
      events: Vec::new(),
      cues: Vec::new(),
      shots: Vec::new(),
      kicks: Vec::new(),
      shooter: WeaponShooter::default(),
      player,
      time: LoopTime::new(Self::STEP),
    }
  }

  /// Gives the actor a new item of `section`.
  pub(crate) fn give(&mut self, section: &str) -> ObjectId {
    self
      .inventory
      .give(&mut self.objects, (self.player, section), 0)
      .expect("given")
  }

  /// Loads `weapon` with `rounds` of ammo type `ammo_type`.
  pub(crate) fn load(&mut self, weapon: ObjectId, (rounds, ammo_type): (u16, u8)) {
    self.objects.set_weapon(
      weapon,
      ObjectWeapon {
        rounds,
        ammo_type,
        addon_flags: 0,
      },
    );
  }

  /// Makes every shot jam.
  pub(crate) fn jam_every_shot(&mut self) {
    self
      .hooks
      .replace(
        WeaponHooks::MISFIRE.name,
        Arc::new(|_: &ObjectRegistry, _: ObjectId, _: f32| -> f32 { 1.0 }) as Arc<WeaponMisfireModifier>,
      )
      .expect("replaced");
  }

  /// Calls `hooks` from the next step on in place of the defaults.
  pub(crate) fn set_hooks(&mut self, hooks: HookRegistry) {
    self.hooks = hooks;
  }

  pub(crate) fn command(&mut self, command: WeaponCommand) {
    let _ = self.weapons.apply(command, ());
  }

  /// Steps for `seconds`.
  pub(crate) fn run(&mut self, seconds: f32) {
    let steps: u32 = (seconds / Self::STEP.as_secs_f32()).round() as u32;

    for _ in 0..steps {
      self.try_step().expect("stepped");
    }
  }

  /// Steps once, answering the step's error.
  pub(crate) fn try_step(&mut self) -> XrfResult<()> {
    self.weapons.step(
      &self.time,
      WeaponsContext {
        objects: &mut self.objects,
        random: &mut self.random,
        inventory: &mut self.inventory,
        player: self.player,
        shooter: self.shooter,
        hooks: &self.hooks,
        events: &mut self.events,
        cues: &mut self.cues,
        shots: &mut self.shots,
        kicks: &mut self.kicks,
      },
    )?;
    self.time.tick += 1;

    Ok(())
  }

  pub(crate) fn get_hand(&self) -> &WeaponHand {
    self.weapons.get_hand().expect("a weapon drawn")
  }

  pub(crate) fn get_rounds(&self, weapon: ObjectId) -> (u16, u8) {
    self
      .objects
      .get_weapons()
      .get(weapon)
      .map_or((0, 0), |row| (row.rounds, row.ammo_type))
  }

  /// The boxes of `section` the actor carries, by their rounds in the inventory's order.
  pub(crate) fn list_boxes(&self, section: &str) -> Vec<u16> {
    self
      .inventory
      .list(&self.objects, self.player)
      .into_iter()
      .filter(|(item, _)| {
        self
          .objects
          .get_records()
          .get(*item)
          .is_some_and(|record| record.section == section)
      })
      .filter_map(|(item, _)| self.objects.get_ammo().get(item).map(|ammo| ammo.rounds))
      .collect()
  }

  /// How many events of the kind `is_kind` picks were told.
  pub(crate) fn count_events(&self, is_kind: impl Fn(&WeaponEventKind) -> bool) -> usize {
    self.events.iter().filter(|event| is_kind(&event.kind)).count()
  }

  /// The shots fired since the last call.
  pub(crate) fn take_shots(&mut self) -> Vec<WeaponShot> {
    std::mem::take(&mut self.shots)
  }

  /// The view kicks since the last call.
  pub(crate) fn take_kicks(&mut self) -> Vec<ViewKick> {
    std::mem::take(&mut self.kicks)
  }

  /// The sounds chosen since the last call, by reference.
  pub(crate) fn take_sounds(&mut self) -> Vec<String> {
    self.cues.drain(..).map(|cue| cue.reference).collect()
  }

  fn items() -> Arc<ItemConfigs> {
    let firearm = |slot: u8, ammo: &[&str]| ItemConfig {
      weight: 3.0,
      slot: Some(slot),
      is_ruck_default: false,
      ammo_classes: ammo.iter().map(|it| String::from(*it)).collect(),
      ..ItemConfig::default()
    };
    let ammo = |size: u16| ItemConfig {
      weight: 0.3,
      box_size: Some(size),
      ..ItemConfig::default()
    };

    Arc::new(ItemConfigs::new([
      (
        String::from(RIFLE),
        ClsId::WpAk74,
        firearm(InventoryConfig::RIFLE_SLOT, &[FMJ, AP]),
      ),
      (
        String::from(PUMP),
        ClsId::WpAshTG,
        firearm(InventoryConfig::PISTOL_SLOT, &[BUCK]),
      ),
      (String::from(FMJ), ClsId::AmmoS, ammo(30)),
      (String::from(AP), ClsId::AmmoS, ammo(30)),
      (String::from(BUCK), ClsId::AmmoS, ammo(10)),
    ]))
  }
}
