use std::sync::Arc;
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_combat::{Shot, ViewState};
use xrf_game_hooks::HookRegistry;
use xrf_game_inventory::{Inventory, InventoryConfig, ItemConfig, ItemConfigs};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectWeapon};
use xrf_game_sound::SoundCue;
use xrf_game_world::{RandomStreams, Store};
use xrf_spawn::ClsId;

use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_difficulty::WeaponDifficulty;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::{WeaponHooks, WeaponMisfireModifier};
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_stores::WeaponStores;
use crate::system::weapon_shooter::WeaponShooter;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;
use crate::tests::fixtures::{AP, BUCK, FMJ, PUMP, RIFLE, configs};

/// The actor on level 0 with an inventory and a view of its own, the one holder, stepping the weapons system 10 ms at
/// a time.
pub(crate) struct Scene {
  configs: WeaponConfigs,
  pub(crate) stores: WeaponStores,
  pub(crate) views: Store<ViewState>,
  pub(crate) objects: ObjectRegistry,
  pub(crate) inventory: Inventory,
  random: RandomStreams,
  hooks: HookRegistry,
  events: Vec<WeaponEvent>,
  cues: Vec<SoundCue>,
  shots: Vec<Shot>,
  /// How far each step that turned the player's view turned it.
  kicks: Vec<ViewState>,
  /// How the player moves, as each step reads it.
  pub(crate) shooter: WeaponShooter,
  pub(crate) player: ObjectId,
  time: LoopTime,
}

impl Scene {
  const STEP: Duration = Duration::from_millis(10);

  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = Self::create(&mut objects, ("actor", ClsId::SActor));
    let mut stores: WeaponStores = WeaponStores::default();
    let mut views: Store<ViewState> = Store::default();

    // Online as the game's player is, so what it is given takes its place at once.
    objects.bring_online(player, 0);
    stores
      .holders
      .insert(player, WeaponHolder::new(WeaponDifficulty::default()), 0);
    views.insert(player, ViewState::default(), 0);

    Self {
      configs: configs(),
      stores,
      views,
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

  /// Adds an online holder of `section` and `class` hitting at `difficulty`'s power, with no view of its own.
  pub(crate) fn add_holder(&mut self, (section, class): (&str, ClsId), difficulty: WeaponDifficulty) -> ObjectId {
    let holder: ObjectId = Self::create(&mut self.objects, (section, class));

    self.objects.bring_online(holder, 0);
    self
      .stores
      .holders
      .insert(holder, WeaponHolder::new(difficulty), self.time.tick);

    holder
  }

  /// Makes the player hit at `difficulty`'s power.
  pub(crate) fn set_difficulty(&mut self, difficulty: WeaponDifficulty) {
    self.update_holder(self.player, |holder| holder.difficulty = difficulty);
  }

  /// Gives the actor a new item of `section`.
  pub(crate) fn give(&mut self, section: &str) -> ObjectId {
    self.give_to(self.player, section)
  }

  /// Gives `owner` a new item of `section`.
  pub(crate) fn give_to(&mut self, owner: ObjectId, section: &str) -> ObjectId {
    self
      .inventory
      .give(&mut self.objects, (owner, section), 0)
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

  /// Asks the player's next step for `command`.
  pub(crate) fn command(&mut self, command: WeaponCommand) {
    self.command_holder(self.player, command);
  }

  /// Asks `holder`'s next step for `command`.
  pub(crate) fn command_holder(&mut self, holder: ObjectId, command: WeaponCommand) {
    self.update_holder(holder, |holder| holder.requests.push(command));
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
    let before: ViewState = self.get_view();

    let shooter: WeaponShooter = self.shooter;

    self.update_holder(self.player, |holder| holder.shooter = shooter);
    Weapons::step(
      &self.time,
      WeaponsContext {
        configs: &self.configs,
        stores: &mut self.stores,
        views: &mut self.views,
        objects: &mut self.objects,
        random: &mut self.random,
        inventory: &mut self.inventory,
        hooks: &self.hooks,
        events: &mut self.events,
        cues: &mut self.cues,
        shots: &mut self.shots,
      },
    )?;
    self.time.tick += 1;

    let after: ViewState = self.get_view();

    if after != before {
      self.kicks.push(ViewState {
        pitch: after.pitch - before.pitch,
        yaw: after.yaw - before.yaw,
      });
    }

    Ok(())
  }

  /// Returns `holder`'s row.
  pub(crate) fn get_holder(&self, holder: ObjectId) -> &WeaponHolder {
    self.stores.holders.get(holder).expect("a holder")
  }

  /// Returns the player's row.
  pub(crate) fn get_player(&self) -> &WeaponHolder {
    self.get_holder(self.player)
  }

  /// Returns `weapon`'s own state once drawn.
  pub(crate) fn get_item(&self, weapon: ObjectId) -> Option<&WeaponItem> {
    self.stores.items.get(weapon)
  }

  /// Returns the player's view.
  pub(crate) fn get_view(&self) -> ViewState {
    self.views.get(self.player).copied().unwrap_or_default()
  }

  pub(crate) fn get_hand(&self) -> &WeaponHand {
    self.get_player().hand.as_ref().expect("a weapon drawn")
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
  pub(crate) fn take_shots(&mut self) -> Vec<Shot> {
    std::mem::take(&mut self.shots)
  }

  /// The turns of the player's view since the last call.
  pub(crate) fn take_kicks(&mut self) -> Vec<ViewState> {
    std::mem::take(&mut self.kicks)
  }

  /// The sounds chosen since the last call, by reference.
  pub(crate) fn take_sounds(&mut self) -> Vec<String> {
    self.cues.drain(..).map(|cue| cue.reference).collect()
  }

  /// Changes `holder`'s row by `change`.
  fn update_holder(&mut self, holder: ObjectId, change: impl FnOnce(&mut WeaponHolder)) {
    change(&mut self.stores.holders.get_mut(holder, self.time.tick).expect("a holder"));
  }

  /// Creates an object of `section` and `class` on level 0 with no row but its record.
  fn create(objects: &mut ObjectRegistry, (section, class): (&str, ClsId)) -> ObjectId {
    objects
      .create(
        ObjectRecord {
          section: String::from(section),
          name: String::from(section),
          class,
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
      .expect("created")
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
