use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use xrf_collections::{HashMap, OrderedMap};
use xrf_game_attributes::{AttributeRegistry, CreatureAttributes};
use xrf_game_contract::{
  ProjectileLaunch, Shot, SoundCue, SoundKind, SoundReference, Strike, ViewState, WeaponCommand,
};
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectItem, ObjectLifecycle, ObjectRecord, ObjectRegistry, ObjectSwitching,
  ObjectWeapon,
};
use xrf_game_world::{Online, RandomStreams, Store};

use crate::attribute::weapon_attribute::WeaponAttribute;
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
use crate::tests::fixtures::{AP, BOLT, BUCK, F1, FMJ, GROZA, KNIFE, LAUNCHER, PUMP, RIFLE, ROUND, SHOTGUN, configs};
use crate::tests::scene_inventory::SceneInventory;

pub(crate) struct Scene {
  pub(crate) configs: WeaponConfigs,
  pub(crate) attributes: AttributeRegistry,
  pub(crate) attribute_rows: Store<CreatureAttributes, Online>,
  pub(crate) stores: WeaponStores,
  pub(crate) views: Store<ViewState, Online>,
  pub(crate) objects: ObjectRegistry,
  pub(crate) inventory: SceneInventory,
  random: RandomStreams,
  hooks: WeaponHooks,
  commands: OrderedMap<ObjectId, Vec<WeaponCommand>>,
  events: Vec<WeaponEvent>,
  cues: Vec<SoundCue>,
  shots: Vec<Shot>,
  launches: Vec<ProjectileLaunch>,
  strikes: Vec<Strike>,
  kicks: Vec<ViewState>,
  pub(crate) shooter: WeaponShooter,
  pub(crate) damage_dealt: f32,
  pub(crate) player: ObjectId,
  time: LoopTime,
}

impl Scene {
  pub(crate) const STEP: Duration = Duration::from_millis(10);

  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let mut attributes: AttributeRegistry = AttributeRegistry::default();

    WeaponAttribute::declare_all(&mut attributes);

    let player: ObjectId = Self::create(&mut objects, "actor");
    let mut stores: WeaponStores = WeaponStores::default();
    let mut views: Store<ViewState, Online> = Store::default();

    // The actor must be online so that the items it is given come online with it.
    objects.bring_online(player, 0);
    objects.set_creature(player, ObjectCreature { health: 1.0 });
    stores.holders.insert(player, WeaponHolder::default(), 0);
    views.insert(player, ViewState::default(), 0);

    Self {
      configs: configs(),
      attributes,
      attribute_rows: Store::default(),
      stores,
      views,
      objects,
      inventory: SceneInventory::new(HashMap::from([
        (EntityName::new(FMJ), 30),
        (EntityName::new(AP), 30),
        (EntityName::new(BUCK), 10),
        (EntityName::new(ROUND), 5),
      ])),
      random: RandomStreams::new(7),
      hooks: WeaponHooks::default(),
      commands: OrderedMap::default(),
      events: Vec::new(),
      cues: Vec::new(),
      shots: Vec::new(),
      launches: Vec::new(),
      strikes: Vec::new(),
      kicks: Vec::new(),
      shooter: WeaponShooter::default(),
      damage_dealt: 1.0,
      player,
      time: LoopTime::new(Self::STEP),
    }
  }

  pub(crate) fn add_holder(&mut self, entity: &str) -> ObjectId {
    let holder: ObjectId = Self::create(&mut self.objects, entity);

    self.objects.bring_online(holder, 0);
    self
      .stores
      .holders
      .insert(holder, WeaponHolder::default(), self.time.tick);

    holder
  }

  pub(crate) fn give(&mut self, entity: &str) -> ObjectId {
    self.give_to(self.player, entity)
  }

  pub(crate) fn give_to(&mut self, owner: ObjectId, entity: &str) -> ObjectId {
    if self.inventory.get_box_size(&EntityName::new(entity)).is_some() {
      return self
        .inventory
        .give(&mut self.objects, owner, &EntityName::new(entity))
        .expect("given");
    }

    if [F1, BOLT, KNIFE].contains(&entity) {
      let item: ObjectId = Self::create(&mut self.objects, entity);

      self.objects.transfer(item, Some(owner), 0);

      return item;
    }

    assert!(
      [RIFLE, PUMP, SHOTGUN, LAUNCHER, GROZA].contains(&entity),
      "the scene gives no '{entity}'"
    );

    let firearm: ObjectId = Self::create(&mut self.objects, entity);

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

  pub(crate) fn activate(&mut self, holder: ObjectId, item: ObjectId) {
    self.inventory.activate(holder, item);
  }

  pub(crate) fn load(&mut self, weapon: ObjectId, rounds: u16, ammo_type: u8) {
    self.objects.set_weapon(weapon, ObjectWeapon { rounds, ammo_type });
  }

  /// Makes the misfire hook jam every shot, and returns the count of its calls.
  pub(crate) fn jam_every_shot(&mut self) -> Arc<AtomicUsize> {
    let calls: Arc<AtomicUsize> = Arc::default();
    let counted: Arc<AtomicUsize> = Arc::clone(&calls);

    self
      .hooks
      .misfire
      .replace(Arc::new(move |_: &ObjectRegistry, _: ObjectId, _: f32| -> f32 {
        counted.fetch_add(1, Ordering::Relaxed);

        1.0
      }) as Arc<WeaponMisfireModifier>);

    calls
  }

  pub(crate) fn command(&mut self, command: WeaponCommand) {
    self.command_holder(self.player, command);
  }

  pub(crate) fn command_holder(&mut self, holder: ObjectId, command: WeaponCommand) {
    self.commands.entry(holder).or_default().push(command);
  }

  pub(crate) fn run(&mut self, seconds: f32) {
    let steps: u32 = (seconds / Self::STEP.as_secs_f32()).round() as u32;

    for _ in 0..steps {
      self.step();
    }
  }

  pub(crate) fn step(&mut self) {
    let before: ViewState = self.get_view();

    let shooter: WeaponShooter = self.shooter;

    self.update_holder(self.player, |holder| holder.shooter = shooter);
    self.inventory.tick = self.time.tick;
    Weapons::step(
      &self.time,
      WeaponsContext {
        configs: &self.configs,
        attributes: &self.attributes,
        attribute_rows: &self.attribute_rows,
        damage_dealt: self.damage_dealt,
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
        launches: &mut self.launches,
        strikes: &mut self.strikes,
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

  /// Forgets what was released since the last call, as the game does at the end of a tick.
  pub(crate) fn forget_released(&mut self) {
    let lifecycle: ObjectLifecycle = self.objects.take_lifecycle();

    self.stores.forget(&lifecycle, self.time.tick);
  }

  /// Settles what changed holder since the last call, as the game does at the end of a tick.
  pub(crate) fn settle_transfers(&mut self) {
    let lifecycle: ObjectLifecycle = self.objects.take_lifecycle();

    Weapons::settle_transfers(
      &self.configs,
      &mut self.stores.items,
      &mut self.objects,
      &mut self.inventory,
      &lifecycle,
      self.time.tick,
    );
  }

  pub(crate) fn get_holder(&self, holder: ObjectId) -> &WeaponHolder {
    self.stores.holders.get(holder).expect("a holder")
  }

  pub(crate) fn get_player(&self) -> &WeaponHolder {
    self.get_holder(self.player)
  }

  pub(crate) fn get_item(&self, weapon: ObjectId) -> Option<&WeaponItem> {
    self.stores.items.get(weapon)
  }

  pub(crate) fn get_view(&self) -> ViewState {
    self.views.get(self.player).copied().unwrap_or_default()
  }

  pub(crate) fn get_hand(&self) -> &WeaponHand {
    self.get_player().hand.as_ref().expect("a weapon drawn")
  }

  pub(crate) fn get_rounds(&self, weapon: ObjectId) -> u16 {
    self.objects.get_weapons().get(weapon).map_or(0, |row| row.rounds)
  }

  pub(crate) fn get_ammo_type(&self, weapon: ObjectId) -> u8 {
    self.objects.get_weapons().get(weapon).map_or(0, |row| row.ammo_type)
  }

  pub(crate) fn list_boxes(&self, entity: &str) -> Vec<u16> {
    self
      .inventory
      .list_ready(&self.objects, self.player)
      .into_iter()
      .filter(|item| {
        self
          .objects
          .get_records()
          .get(*item)
          .is_some_and(|record| record.entity == EntityName::new(entity))
      })
      .filter_map(|item| self.objects.get_ammo().get(item).map(|ammo| ammo.rounds))
      .collect()
  }

  pub(crate) fn count_events(&self, is_kind: impl Fn(&WeaponEventKind) -> bool) -> usize {
    self.events.iter().filter(|event| is_kind(&event.kind)).count()
  }

  pub(crate) fn is_last_shot_suppressed(&self) -> bool {
    self
      .events
      .iter()
      .rev()
      .find_map(|event| match event.kind {
        WeaponEventKind::Shot { is_suppressed, .. } => Some(is_suppressed),
        _ => None,
      })
      .expect("a shot")
  }

  pub(crate) fn take_shots(&mut self) -> Vec<Shot> {
    std::mem::take(&mut self.shots)
  }

  pub(crate) fn take_launches(&mut self) -> Vec<ProjectileLaunch> {
    std::mem::take(&mut self.launches)
  }

  pub(crate) fn take_strikes(&mut self) -> Vec<Strike> {
    std::mem::take(&mut self.strikes)
  }

  pub(crate) fn take_kicks(&mut self) -> Vec<ViewState> {
    std::mem::take(&mut self.kicks)
  }

  pub(crate) fn take_sounds(&mut self) -> Vec<String> {
    self
      .cues
      .drain(..)
      .map(|cue| match cue.reference {
        SoundReference::Definition(name) => name,
        SoundReference::Path(path) => panic!("a weapon names definitions: {path}"),
      })
      .collect()
  }

  pub(crate) fn take_sound_kinds(&mut self) -> Vec<SoundKind> {
    self.cues.drain(..).map(|cue| cue.kind).collect()
  }

  /// Puts a new item `entity` in a slot of `weapon`.
  pub(crate) fn fit(&mut self, weapon: ObjectId, entity: &str) -> ObjectId {
    let item: ObjectId = Self::create(&mut self.objects, entity);

    self.objects.transfer(item, Some(weapon), self.time.tick);

    item
  }

  pub(crate) fn update_holder(&mut self, holder: ObjectId, change: impl FnOnce(&mut WeaponHolder)) {
    change(&mut self.stores.holders.get_mut(holder, self.time.tick).expect("a holder"));
  }

  fn create(objects: &mut ObjectRegistry, entity: &str) -> ObjectId {
    objects
      .create(
        ObjectRecord {
          entity: EntityName::new(entity),
          name: String::from(entity),
          position: Default::default(),
          direction: Default::default(),
          game_vertex: Some(GraphVertexId::of_index(0)),
          placement: None,
          story_id: None,
          switching: ObjectSwitching::ByDistance,
          is_level_scoped: false,
        },
        Some(LevelId::new(0, "shore")),
      )
      .expect("created")
  }
}
