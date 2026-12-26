use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_hooks::EventBuffer;
use xrf_game_loop::LoopTime;

use crate::alife_context::AlifeContext;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::AlifeListener;
use crate::switch::alife_switch::AlifeSwitch;
use crate::switch::alife_switch_report::AlifeSwitchReport;

/// A-Life, which switches objects online and offline and updates offline ones, as `CALifeUpdateManager::update` does.
///
/// Every update interval (265 ms in Call of Pripyat) it sweeps the current level, then updates the next offline objects
/// of all levels. It keeps no state: [`crate::AlifeState`] and the registry hold it.
#[derive(Clone, Copy, Debug)]
pub struct Alife;

impl Alife {
  /// Counts the update interval down by the step's time, and updates when it ends.
  ///
  /// An update sweeps the context's level, unless the actor is off the graph, and runs the schedule. It then sends each
  /// switch, in id order, to `alife.on_switched` and to the context's events.
  ///
  /// # Errors
  ///
  /// Returns no error at present.
  pub fn step(time: &LoopTime, context: AlifeContext<'_>) -> XrfResult<()> {
    let AlifeContext {
      settings,
      state,
      objects,
      hooks,
      level,
      actor,
      events,
    } = context;

    state.until_update = state.until_update.saturating_sub(time.step);

    if !state.until_update.is_zero() {
      return Ok(());
    }

    state.until_update = settings.get_update_interval();

    // The wall clock is read only when a log line is written, and never affects the state.
    let started: Option<Instant> = (time.tick == 0 || log::log_enabled!(log::Level::Debug)).then(Instant::now);

    let on_switched: &AlifeListener = hooks.on_switched.get();
    let mut told: EventBuffer<AlifeEvent> = EventBuffer::default();

    // While the actor is on no level of the graph, the switch rests and offline objects still update.
    state.last_switch = {
      xrf_profiler::scope!("alife switch");

      match level {
        Some(level) => AlifeSwitch::sweep(objects, hooks, &mut told, level, actor, settings, time.tick),
        None => AlifeSwitchReport::default(),
      }
    };
    state.last_schedule = {
      xrf_profiler::scope!("alife schedule");

      state.schedule.update(
        objects,
        usize::try_from(settings.objects_per_update).unwrap_or(usize::MAX),
        time.tick,
      )
    };

    // Events go out in id order after all the update's writes, first to the hook and then to the game.
    {
      xrf_profiler::scope!("alife hooks");

      for event in told.drain() {
        on_switched(objects, &event);
        events.push(event);
      }
    }

    let switch: AlifeSwitchReport = state.last_switch;

    let elapsed: Duration = started.map(|started| started.elapsed()).unwrap_or_default();

    if time.tick == 0 {
      // The number that share the schedule shows how long each waits for its turn.
      let waiting: usize = objects
        .get_schedules()
        .iter()
        .filter(|(id, _)| objects.needs_update(*id))
        .count();

      log::info!(
        "A-Life's first update weighed {} objects, {} online, and updated {} of {waiting} offline objects needing \
         updates, in {elapsed:.2?}",
        switch.swept,
        objects.get_online().len(),
        state.last_schedule.updated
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
