use std::convert::Infallible;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_hooks::EventBuffer;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectLifecycle, ObjectRegistry, StateDigest, StateHasher};

use crate::alife_context::AlifeContext;
use crate::alife_data::AlifeData;
use crate::alife_status::AlifeStatus;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::{AlifeHooks, AlifeListener};
use crate::schedule::alife_schedule::AlifeSchedule;
use crate::schedule::alife_schedule_report::AlifeScheduleReport;
use crate::settings::alife_settings::AlifeSettings;
use crate::switch::alife_switch::AlifeSwitch;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// A-Life game loop system. Every update interval (265 ms in Call of Pripyat) it sweeps the current level's switch,
/// then updates the next offline objects of every level, as `CALifeUpdateManager::update` does. It lives for the whole
/// game and takes the actor's level each step.
#[derive(Clone, Debug, PartialEq)]
pub struct Alife {
  settings: AlifeSettings,
  data: AlifeData,
  /// Simulated time left before the next update; the first comes at the first step.
  until_update: Duration,
  schedule: AlifeSchedule,
  /// Result of the last update's sweep and schedule.
  last_switch: AlifeSwitchReport,
  last_schedule: AlifeScheduleReport,
}

impl Alife {
  /// Creates A-Life with `settings` over `data`.
  pub fn new(settings: AlifeSettings, data: AlifeData) -> Self {
    Self {
      settings,
      data,
      until_update: Duration::ZERO,
      schedule: AlifeSchedule::default(),
      last_switch: AlifeSwitchReport::default(),
      last_schedule: AlifeScheduleReport::default(),
    }
  }

  pub fn get_settings(&self) -> &AlifeSettings {
    &self.settings
  }

  pub fn get_data(&self) -> &AlifeData {
    &self.data
  }

  /// Returns the simulated time left before the next update.
  pub fn get_until_update(&self) -> Duration {
    self.until_update
  }

  /// Returns the offline schedule's position.
  pub fn get_schedule(&self) -> &AlifeSchedule {
    &self.schedule
  }

  pub fn get_last_switch(&self) -> &AlifeSwitchReport {
    &self.last_switch
  }

  pub fn get_last_schedule(&self) -> &AlifeScheduleReport {
    &self.last_schedule
  }

  /// Returns its status over `objects` in constant time: counts and its own numbers.
  pub fn get_status(&self, objects: &ObjectRegistry) -> AlifeStatus {
    AlifeStatus {
      objects: objects.get_records().len(),
      online: objects.get_online().len(),
      squads: objects.get_groups().len(),
      members: objects.get_members().len(),
      online_distance: self.settings.get_online_distance(),
      offline_distance: self.settings.get_offline_distance(),
      until_update: self.until_update,
      last_switch: self.last_switch,
      last_schedule: self.last_schedule,
    }
  }
}

impl StateDigest for Alife {
  /// Digests the state kept between updates: time to the next update and the schedule position.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Read from the configs at the game's start and never written by a step.
      settings: _,
      // Read once from the tree and shared, never written during a game.
      data: _,
      until_update,
      schedule,
      // What the last update did, told to readers: no step reads it back, and the ticks it carries would part two
      // states that agree on everything A-Life acts on.
      last_switch: _,
      last_schedule: _,
    } = self;

    until_update.digest(hasher);
    schedule.digest(hasher);
  }
}

impl LoopSystem for Alife {
  /// No external commands yet.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = AlifeContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Keeps no row per object: its schedule's cursor is an id the walk passes on once it names nothing.
  fn apply_deferred(&mut self, _: &ObjectLifecycle) {}

  fn step(&mut self, time: &LoopTime, context: AlifeContext<'_>) -> XrfResult<()> {
    self.until_update = self.until_update.saturating_sub(time.step);

    if !self.until_update.is_zero() {
      return Ok(());
    }

    self.until_update = self.settings.get_update_interval();

    // The wall clock is read for the log alone, and only where a line is written: nothing of the state depends on it.
    let started: Option<Instant> = (time.tick == 0 || log::log_enabled!(log::Level::Debug)).then(Instant::now);

    // Read before anything is written, so a missing hook faults the step whole rather than half told.
    let on_switched: Arc<AlifeListener> = context.hooks.get(&AlifeHooks::ON_SWITCHED)?;
    let mut told: EventBuffer<AlifeEvent> = EventBuffer::default();

    // While the actor is on no level the graph holds, the switch rests and offline life goes on.
    self.last_switch = {
      xrf_profiler::scope!("alife switch");

      match context.level {
        Some(level) => AlifeSwitch::sweep(
          context.objects,
          context.hooks,
          &mut told,
          level,
          context.actor,
          &self.settings,
          time.tick,
        )?,
        None => AlifeSwitchReport::default(),
      }
    };
    self.last_schedule = {
      xrf_profiler::scope!("alife schedule");

      self.schedule.update(
        context.objects,
        usize::try_from(self.settings.objects_per_update).unwrap_or(usize::MAX),
        time.tick,
      )
    };

    // Told once the update's writes are done, in id order: to the event hook, then out to the game.
    {
      xrf_profiler::scope!("alife hooks");

      for event in told.drain() {
        on_switched(context.objects, &event);
        context.events.push(event);
      }
    }

    let switch: AlifeSwitchReport = self.last_switch;

    let elapsed: Duration = started.map(|started| started.elapsed()).unwrap_or_default();

    if time.tick == 0 {
      // Counted for the log once: how many share the schedule sets how long each waits for its turn.
      let waiting: usize = context
        .objects
        .get_schedules()
        .iter()
        .filter(|(id, _)| context.objects.needs_update(*id))
        .count();

      log::info!(
        "A-Life's first update weighed {} objects, {} online, and updated {} of {waiting} offline objects needing \
         updates, in {elapsed:.2?}",
        switch.swept,
        context.objects.get_online().len(),
        self.last_schedule.updated
      );
    } else if switch.went_online + switch.went_offline > 0 {
      log::debug!(
        "A-Life switched {} online and {} offline of {} at tick {} in {elapsed:.2?}",
        switch.went_online,
        switch.went_offline,
        switch.swept,
        time.tick
      );
    }

    Ok(())
  }
}
