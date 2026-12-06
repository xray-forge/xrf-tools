use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_world::{RandomStreams, RowMut, Store};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_difficulty::WeaponDifficulty;
use crate::hooks::weapon_hooks::{WeaponHooks, WeaponListener, WeaponMisfireModifier};
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_dispersion::WeaponDispersion;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_holder::WeaponHolder;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::state::weapon_stores::WeaponStores;
use crate::system::holder_context::HolderContext;
use crate::system::weapons_context::WeaponsContext;

/// Firearms as `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` run them, for every holder: the weapon in a
/// holder's hand shows, idles, fires its queue at its rate, reloads from the boxes it carries, jams as it wears,
/// switches fire modes, aims and hides, each state timed by the hud motion it plays. The rules keep no state: a step
/// lends one holder's row at a time, in id order, to this view of it, and writes it back. Commands wait for the next
/// step, which takes them in order before it moves the motions and the queue on, as `CWeapon::Action` acts between
/// frames.
#[derive(Debug)]
pub struct Weapons<'a> {
  configs: &'a WeaponConfigs,
  /// Microseconds of loop time stepped, the clock motions run on, and the tick being stepped.
  pub(crate) now: u64,
  pub(crate) tick: u64,
  pub(crate) hand: Option<WeaponHand>,
  /// Each online firearm's fire mode and jam, kept once it was drawn.
  pub(crate) items: &'a mut Store<WeaponItem>,
  /// The holder's dispersion, which the crosshair shows and each shot draws from.
  pub(crate) dispersion: WeaponDispersion,
  /// The holder's eye forward at the last step, from which the view's turning is measured.
  pub(crate) view: Vec3,
  /// Which of a weapon's hit powers the holder's shots carry.
  pub(crate) difficulty: WeaponDifficulty,
  /// The holder's camera recoil while its shots climb or relax.
  pub(crate) recoil: Option<WeaponRecoil>,
}

impl<'a> Weapons<'a> {
  /// Kind of the draws picking which variant of a hud motion plays.
  pub(crate) const MOTION_DOMAIN: u64 = RandomAddress::domain("weapons.motion");

  /// Kind of the draws picking which variant of a sound layer plays.
  pub(crate) const SOUND_DOMAIN: u64 = RandomAddress::domain("weapons.sound");

  /// Kind of the draws deciding whether a shot misfires.
  pub(crate) const MISFIRE_DOMAIN: u64 = RandomAddress::domain("weapons.misfire");

  /// Moves the clock on, then steps each holder in id order: draws or puts away the weapon its hand asks for, takes
  /// its commands in order, then moves its motion, queue and recoil on. Each thing done goes to the events, then to
  /// its sounds and the event hook; a recoil turns the holder's view where it has one.
  ///
  /// # Errors
  ///
  /// Returns a missing hook point, before anything is written.
  pub fn step(time: &LoopTime, context: WeaponsContext<'_>) -> XrfResult<()> {
    let WeaponsContext {
      configs,
      stores: WeaponStores { now, holders, items },
      views,
      objects,
      random,
      inventory,
      hooks,
      events,
      cues,
      shots,
    } = context;
    // Read before anything is written, so a missing hook faults the step whole.
    let misfire: Arc<WeaponMisfireModifier> = hooks.get(&WeaponHooks::MISFIRE)?;
    let listener: Arc<WeaponListener> = hooks.get(&WeaponHooks::ON_EVENT)?;
    let first: usize = events.len();
    let seconds: f32 = time.step.as_secs_f32();

    *now += u64::try_from(time.step.as_micros()).unwrap_or(u64::MAX);

    for (id, mut row) in holders.iter_mut(time.tick) {
      let holder: &mut WeaponHolder = &mut row;
      let mut weapons: Weapons<'_> = Weapons {
        configs,
        now: *now,
        tick: time.tick,
        hand: holder.hand.take(),
        items: &mut *items,
        dispersion: holder.dispersion,
        view: holder.view,
        difficulty: holder.difficulty,
        recoil: holder.recoil.take(),
      };
      let mut context: HolderContext<'_> = HolderContext {
        objects: &mut *objects,
        random: &mut *random,
        inventory: &mut *inventory,
        holder: id,
        shooter: holder.shooter,
        view: views.get_mut(id, time.tick),
        events: &mut *events,
        shots: &mut *shots,
      };
      let requests: Vec<WeaponCommand> = std::mem::take(&mut holder.requests);

      weapons.sync_hand(&mut context);

      for command in requests {
        weapons.act(command, &mut context);
      }

      weapons.update_dispersion(&context, seconds);
      weapons.update((seconds, &*misfire), &mut context);
      weapons.update_recoil(seconds, &mut context);

      holder.hand = weapons.hand;
      holder.dispersion = weapons.dispersion;
      holder.view = weapons.view;
      holder.recoil = weapons.recoil;
    }

    Self::choose_sounds((configs, &events[first..]), (objects, random, time.tick), cues);

    for event in &events[first..] {
      listener(objects, event);
    }

    Ok(())
  }

  /// The configs, lent apart from the view so a step may hold one while it changes the hand.
  pub(crate) fn share_configs(&self) -> &'a WeaponConfigs {
    self.configs
  }

  pub(crate) fn get_configs(&self) -> &WeaponConfigs {
    self.configs
  }

  /// The fire mode and jam of `weapon`, starting at its config's last mode unjammed.
  pub(crate) fn get_item_or_new(&mut self, (weapon, config): (ObjectId, &WeaponConfig)) -> RowMut<'_, WeaponItem> {
    if !self.items.contains(weapon) {
      self.items.insert(
        weapon,
        WeaponItem {
          fire_mode: config.get_start_fire_mode(),
          is_misfired: false,
        },
        self.tick,
      );
    }

    self
      .items
      .get_mut(weapon, self.tick)
      .expect("a firearm's state was just inserted")
  }

  /// Whether `weapon` is jammed.
  pub(crate) fn is_misfired(&self, weapon: ObjectId) -> bool {
    self.items.get(weapon).is_some_and(|item| item.is_misfired)
  }

  /// `weapon`'s next stream of `domain` this tick, so one weapon's draws never shift another's.
  pub(crate) fn next_stream(&self, domain: u64, weapon: ObjectId, random: &mut RandomStreams) -> RandomStream {
    random.next(domain, weapon, self.tick)
  }

  /// A whole number below `bound` drawn from `stream`; zero for a bound of one or none.
  pub(crate) fn draw_below(mut stream: RandomStream, bound: usize) -> usize {
    usize::try_from(stream.below(bound as u64)).unwrap_or(0)
  }

  /// Where `holder` stands, the place its weapon sounds from.
  pub(crate) fn get_holder_position(objects: &ObjectRegistry, holder: ObjectId) -> Vec3 {
    objects.get_place(holder).map_or(Vec3::ZERO, |place| place.position)
  }
}
