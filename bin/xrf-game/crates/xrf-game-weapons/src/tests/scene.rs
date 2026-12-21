use std::sync::Arc;
use std::time::Duration;

use xrf_collections::{HashMap, OrderedMap};
use xrf_game_contract::{Difficulty, Shot, SoundCue, SoundKind, ViewState, WeaponCommand};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectItem, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectWeapon};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_spawn::ClsId;

use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event::WeaponEvent;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hooks::weapon_hooks::{WeaponHooks, WeaponMisfireModifier};
use crate::inventory::holder_inventory::HolderInventory;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_stores::WeaponStores;
use crate::system::weapon_shooter::WeaponShooter;
use crate::system::weapons::Weapons;
use crate::system::weapons_context::WeaponsContext;
use crate::tests::fixtures::{AP, BUCK, FMJ, PUMP, RIFLE, configs};
use crate::tests::scene_inventory::SceneInventory;

/// The actor on level 0 with an inventory and a view of its own, the one holder, stepping the weapons system 10 ms at
/// a time at the game's difficulty. What a holder is given stays out of its hand until [`Self::activate`] puts it
/// there.
pub(crate) struct Scene {
  configs: WeaponConfigs,
  pub(crate) stores: WeaponStores,
  pub(crate) views: Store<ViewState, Online>,
  pub(crate) objects: ObjectRegistry,
  pub(crate) inventory: SceneInventory,
  random: RandomStreams,
  hooks: WeaponHooks,
  /// What each holder is asked of the next step.
  commands: OrderedMap<ObjectId, Vec<WeaponCommand>>,
  events: Vec<WeaponEvent>,
  cues: Vec<SoundCue>,
  shots: Vec<Shot>,
  /// How far each step that turned the player's view turned it.
  kicks: Vec<ViewState>,
  /// How the player moves, as each step reads it.
  pub(crate) shooter: WeaponShooter,
  /// The game's difficulty, whose hit power the player's shots carry.
  pub(crate) difficulty: Difficulty,
  pub(crate) player: ObjectId,
  time: LoopTime,
}

impl Scene {
  const STEP: Duration = Duration::from_millis(10);

  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let player: ObjectId = Self::create(&mut objects, "actor", ClsId::SActor);
    let mut stores: WeaponStores = WeaponStores::default();
    let mut views: Store<ViewState, Online> = Store::default();

    // Online as the game's player is, so what it is given comes online with it.
    objects.bring_online(player, 0);
    stores.holders.insert(player, WeaponHolder::default(), 0);
    views.insert(player, ViewState::default(), 0);

    Self {
      configs: configs(),
      stores,
      views,
      objects,
      inventory: SceneInventory::new(HashMap::from([
        (String::from(FMJ), 30),
        (String::from(AP), 30),
        (String::from(BUCK), 10),
      ])),
      random: RandomStreams::new(7),
      hooks: WeaponHooks::default(),
      commands: OrderedMap::default(),
      events: Vec::new(),
      cues: Vec::new(),
      shots: Vec::new(),
      kicks: Vec::new(),
      shooter: WeaponShooter::default(),
      difficulty: Difficulty::default(),
      player,
      time: LoopTime::new(Self::STEP),
    }
  }

  /// Adds an online holder of `section` and `class`, with no view of its own.
  pub(crate) fn add_holder(&mut self, section: &str, class: ClsId) -> ObjectId {
    let holder: ObjectId = Self::create(&mut self.objects, section, class);

    self.objects.bring_online(holder, 0);
    self
      .stores
      .holders
      .insert(holder, WeaponHolder::default(), self.time.tick);

    holder
  }

  /// Gives the actor a new item of `section`.
  pub(crate) fn give(&mut self, section: &str) -> ObjectId {
    self.give_to(self.player, section)
  }

  /// Gives `owner` a new item of `section`, out of its hand: a full box of an ammo section the scene boxes, or the
  /// rifle or the pump, new with an empty magazine.
  pub(crate) fn give_to(&mut self, owner: ObjectId, section: &str) -> ObjectId {
    if self.inventory.get_box_size(section).is_some() {
      return self.inventory.give(&mut self.objects, owner, section).expect("given");
    }

    let class: ClsId = match section {
      RIFLE => ClsId::WpAk74,
      PUMP => ClsId::WpAshTG,
      _ => panic!("the scene gives no '{section}'"),
    };
    let firearm: ObjectId = Self::create(&mut self.objects, section, class);

    self.objects.set_item(
      firearm,
      ObjectItem {
        condition: ObjectItem::NEW_CONDITION,
      },
    );
    self.load(firearm, 0, 0);
    self.objects.transfer(firearm, Some(owner), 0);

    firearm
  }

  /// Puts `item` in `holder`'s hand.
  pub(crate) fn activate(&mut self, holder: ObjectId, item: ObjectId) {
    self.inventory.activate(holder, item);
  }

  /// Loads `weapon` with `rounds` of ammo type `ammo_type`.
  pub(crate) fn load(&mut self, weapon: ObjectId, rounds: u16, ammo_type: u8) {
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
      .misfire
      .replace(Arc::new(|_: &ObjectRegistry, _: ObjectId, _: f32| -> f32 { 1.0 }) as Arc<WeaponMisfireModifier>);
  }

  /// Asks the player's next step for `command`.
  pub(crate) fn command(&mut self, command: WeaponCommand) {
    self.command_holder(self.player, command);
  }

  /// Asks `holder`'s next step for `command`.
  pub(crate) fn command_holder(&mut self, holder: ObjectId, command: WeaponCommand) {
    self.commands.entry(holder).or_default().push(command);
  }

  /// Steps for `seconds`.
  pub(crate) fn run(&mut self, seconds: f32) {
    let steps: u32 = (seconds / Self::STEP.as_secs_f32()).round() as u32;

    for _ in 0..steps {
      self.step();
    }
  }

  /// Steps once.
  pub(crate) fn step(&mut self) {
    let before: ViewState = self.get_view();

    let shooter: WeaponShooter = self.shooter;

    self.update_holder(self.player, |holder| holder.shooter = shooter);
    self.inventory.tick = self.time.tick;
    Weapons::step(
      &self.time,
      WeaponsContext {
        configs: &self.configs,
        difficulty: self.difficulty,
        player: self.player,
        commands: &self.commands,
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
    );
    self.commands.clear();
    self.time.tick += 1;

    let after: ViewState = self.get_view();

    if after != before {
      self.kicks.push(ViewState {
        pitch: after.pitch - before.pitch,
        yaw: after.yaw - before.yaw,
      });
    }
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

  /// Returns the rounds in `weapon`'s magazine, none for an item that is no weapon.
  pub(crate) fn get_rounds(&self, weapon: ObjectId) -> u16 {
    self.objects.get_weapons().get(weapon).map_or(0, |row| row.rounds)
  }

  /// Returns the loaded rounds' place in `weapon`'s `ammo_class` list, the first for an item that is no weapon.
  pub(crate) fn get_ammo_type(&self, weapon: ObjectId) -> u8 {
    self.objects.get_weapons().get(weapon).map_or(0, |row| row.ammo_type)
  }

  /// The boxes of `section` the actor carries, by their rounds in the inventory's order.
  pub(crate) fn list_boxes(&self, section: &str) -> Vec<u16> {
    self
      .inventory
      .list_items(&self.objects, self.player)
      .into_iter()
      .filter(|item| {
        self
          .objects
          .get_records()
          .get(*item)
          .is_some_and(|record| record.section == section)
      })
      .filter_map(|item| self.objects.get_ammo().get(item).map(|ammo| ammo.rounds))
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

  /// What the sounds chosen since the last call are.
  pub(crate) fn take_sound_kinds(&mut self) -> Vec<SoundKind> {
    self.cues.drain(..).map(|cue| cue.kind).collect()
  }

  /// Changes `holder`'s row by `change`.
  fn update_holder(&mut self, holder: ObjectId, change: impl FnOnce(&mut WeaponHolder)) {
    change(&mut self.stores.holders.get_mut(holder, self.time.tick).expect("a holder"));
  }

  /// Creates an object of `section` and `class` on level 0 with no row but its record.
  fn create(objects: &mut ObjectRegistry, section: &str, class: ClsId) -> ObjectId {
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
}
