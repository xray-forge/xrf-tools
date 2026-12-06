use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, StateDigest, StateHasher};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_difficulty::WeaponDifficulty;
use crate::hooks::weapon_hooks::{WeaponHooks, WeaponListener, WeaponMisfireModifier};
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_dispersion::WeaponDispersion;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_item::WeaponItem;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::system::weapon_shooter::WeaponShooter;
use crate::system::weapons_context::WeaponsContext;

/// The player's firearms as `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` run them: the weapon in hand shows,
/// idles, fires its queue at its rate, reloads from the boxes it carries, jams as it wears, switches fire modes, aims
/// and hides, each state timed by the hud motion it plays. Commands wait for the next step, which takes them in order
/// before it moves the motions and the queue on, as `CWeapon::Action` acts between frames.
#[derive(Debug)]
pub struct Weapons {
  configs: Arc<WeaponConfigs>,
  /// The game's seed and the draws made from it: each motion variant and misfire draws once at its own address.
  pub(crate) seed: u64,
  draws: u64,
  /// Microseconds of loop time stepped, the clock motions run on, and the tick being stepped.
  pub(crate) now: u64,
  pub(crate) tick: u64,
  pub(crate) hand: Option<WeaponHand>,
  /// Each online firearm's fire mode and jam, kept once it was drawn.
  pub(crate) items: BTreeMap<ObjectId, WeaponItem>,
  /// Commands taken since the last step.
  requests: Vec<WeaponCommand>,
  /// The player's dispersion, which the crosshair shows and each shot draws from.
  pub(crate) dispersion: WeaponDispersion,
  /// The player's eye forward at the last step, from which the view's turning is measured.
  pub(crate) view: Vec3,
  /// Which of a weapon's hit powers the player's shots carry.
  pub(crate) difficulty: WeaponDifficulty,
  /// The player's camera recoil while its shots climb or relax.
  pub(crate) recoil: Option<WeaponRecoil>,
}

impl Weapons {
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("weapons");

  pub fn new(configs: Arc<WeaponConfigs>, seed: u64) -> Self {
    Self {
      configs,
      seed,
      draws: 0,
      now: 0,
      tick: 0,
      hand: None,
      items: BTreeMap::new(),
      requests: Vec::new(),
      dispersion: WeaponDispersion::default(),
      view: WeaponShooter::default().view,
      difficulty: WeaponDifficulty::default(),
      recoil: None,
    }
  }

  /// Returns the system firing the player's shots at `difficulty`'s hit power.
  #[must_use]
  pub fn with_difficulty(self, difficulty: WeaponDifficulty) -> Self {
    Self { difficulty, ..self }
  }

  /// The player's dispersion as it eases, in radians.
  pub fn get_dispersion(&self) -> &WeaponDispersion {
    &self.dispersion
  }

  /// The player's camera recoil while its shots climb or relax.
  pub fn get_recoil(&self) -> Option<&WeaponRecoil> {
    self.recoil.as_ref()
  }

  pub fn get_configs(&self) -> &WeaponConfigs {
    &self.configs
  }

  /// The firearm the player has drawn; `None` with empty hands, another item in hand, or while one shows after the last
  /// hid.
  pub fn get_hand(&self) -> Option<&WeaponHand> {
    self.hand.as_ref()
  }

  /// The fire mode and jam of `weapon`, once drawn while online.
  pub fn get_item(&self, weapon: ObjectId) -> Option<&WeaponItem> {
    self.items.get(&weapon)
  }

  /// Microseconds of loop time stepped, the clock motion starts and ends are on.
  pub fn get_now(&self) -> u64 {
    self.now
  }

  /// The configs, shared so a step may hold one while it changes the hand.
  pub(crate) fn share_configs(&self) -> Arc<WeaponConfigs> {
    Arc::clone(&self.configs)
  }

  /// The fire mode and jam of `weapon`, starting at its config's last mode unjammed.
  pub(crate) fn get_item_or_new(&mut self, (weapon, config): (ObjectId, &WeaponConfig)) -> &mut WeaponItem {
    self.items.entry(weapon).or_insert_with(|| WeaponItem {
      fire_mode: config.get_start_fire_mode(),
      is_misfired: false,
    })
  }

  /// A whole number below `bound`, drawn at its own address; zero for a bound of one or none.
  pub(crate) fn draw_below(&mut self, bound: usize) -> usize {
    if bound <= 1 {
      return 0;
    }

    usize::try_from(self.next_stream().below(bound as u64)).unwrap_or(0)
  }

  /// A number in `[0, 1)`, drawn at its own address.
  pub(crate) fn draw_unit(&mut self) -> f32 {
    self.next_stream().next_f32()
  }

  fn next_stream(&mut self) -> RandomStream {
    let stream: RandomStream = RandomStream::new(
      self.seed,
      RandomAddress {
        domain: Self::RANDOM_DOMAIN,
        entity: self.draws,
        ..RandomAddress::default()
      },
    );

    self.draws += 1;
    stream
  }
}

impl StateDigest for Weapons {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Read from the tree at the game's start; no step writes it.
      configs: _,
      seed,
      draws,
      now,
      tick,
      hand,
      items,
      requests,
      dispersion,
      view,
      difficulty,
      recoil,
    } = self;

    seed.digest(hasher);
    draws.digest(hasher);
    now.digest(hasher);
    tick.digest(hasher);
    hand.digest(hasher);
    items.digest(hasher);
    requests.digest(hasher);
    dispersion.digest(hasher);
    view.digest(hasher);
    difficulty.digest(hasher);
    recoil.digest(hasher);
  }
}

impl LoopSystem for Weapons {
  type Command = WeaponCommand;
  /// Every command is taken: one the weapon cannot act on is ignored at the step, as X-Ray ignores a key.
  type Error = std::convert::Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = WeaponsContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: WeaponCommand, (): ()) -> LoopOutcome<std::convert::Infallible> {
    self.requests.push(command);

    LoopOutcome::Taken
  }

  /// Moves the clock on, draws or puts away the weapon the player's hand asks for, takes the commands in order, then
  /// moves the motion, the queue and the recoil on; each thing done goes to the events, its sounds and the event hook,
  /// and the recoil's turn of the view to the kicks.
  fn step(&mut self, time: &LoopTime, mut context: WeaponsContext<'_>) -> XrfResult<()> {
    // Read before anything is written, so a missing hook faults the step whole.
    let misfire: Arc<WeaponMisfireModifier> = context.hooks.get(&WeaponHooks::MISFIRE)?;
    let listener: Arc<WeaponListener> = context.hooks.get(&WeaponHooks::ON_EVENT)?;
    let first: usize = context.events.len();
    let requests: Vec<WeaponCommand> = std::mem::take(&mut self.requests);

    self.now += u64::try_from(time.step.as_micros()).unwrap_or(u64::MAX);
    self.tick = time.tick;
    self.sync_hand(&mut context);

    for command in requests {
      self.act(command, &mut context);
    }

    self.update_dispersion(&context, time.step.as_secs_f32());
    self.update((time.step.as_secs_f32(), &*misfire), &mut context);
    self.update_recoil(time.step.as_secs_f32(), &mut context);
    self.choose_sounds(first, &mut context);

    for event in &context.events[first..] {
      listener(context.objects, event);
    }

    Ok(())
  }

  /// Forgets what a firearm released or gone offline kept, and a hand or recoil of it, as its client object goes.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    for gone in lifecycle.get_released().iter().chain(lifecycle.get_offline()) {
      self.items.remove(gone);

      if self.hand.as_ref().is_some_and(|hand| hand.item == *gone) {
        self.hand = None;
      }

      if self.recoil.is_some_and(|recoil| recoil.weapon == *gone) {
        self.recoil = None;
      }
    }
  }
}
