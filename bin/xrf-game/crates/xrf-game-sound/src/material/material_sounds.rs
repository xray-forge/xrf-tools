use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_hooks::HookPoint;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, StateDigest, StateHasher};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::contact::material_contact::MaterialContact;
use crate::contact::material_contact_kind::MaterialContactKind;
use crate::cue::sound_cue::SoundCue;
use crate::cue::sound_cue_kind::SoundCueKind;
use crate::hooks::sound_hooks::{SoundCueModifier, SoundHooks};
use crate::material::last_step_sound::LastStepSound;
use crate::material::material_sound_set::MaterialSoundSet;
use crate::material::material_sound_table::MaterialSoundTable;
use crate::material::material_sounds_config::MaterialSoundsConfig;
use crate::material::material_sounds_context::MaterialSoundsContext;

/// The sounds objects make meeting materials, chosen in the loop so a replay chooses alike and scripts may change them:
/// a step plays one of the pair's step sounds, never the last again (`material_sound::play_next`). X-Ray leaves the
/// jump and the landing to scripts; the defaults here sound a jump as a running step and a landing as a step, a hard
/// one at full weight with the pair's collide sound by X-Ray's impact volume. Each kind's hook point gets the default
/// cues and returns those to play.
#[derive(Debug)]
pub struct MaterialSounds {
  table: Arc<MaterialSoundTable>,
  config: MaterialSoundsConfig,
  /// Step sound each object played last.
  last_steps: BTreeMap<ObjectId, LastStepSound>,
}

impl MaterialSounds {
  /// Step power a jump pushes off with, a running step's.
  pub const JUMP_POWER: f32 = 0.9;

  /// Contact speed in m/s over which a landing is hard, as X-Ray's landing state takes it (`mcLanding`).
  pub const HARD_LANDING_SPEED: f32 = 4.0;

  /// Step power of a soft landing, a running step's.
  pub const SOFT_LANDING_POWER: f32 = 0.9;

  /// Step power of a hard landing, a sprinting step's.
  pub const HARD_LANDING_POWER: f32 = 1.3;

  /// Metres above the feet a sound plays at (`CStepManager::material_sound::play_next`).
  pub const SOUND_HEIGHT: f32 = 0.5;

  /// Contact speed X-Ray's character impact volume counts from and the span it spreads over
  /// (`CharacterEffectPars::vel_cret_sound`, `sqrt(mass_limit) * default_l_limit`).
  const IMPACT_SPAN: f32 = 100.0 * 150.0 - 20.0;

  const RANDOM_DOMAIN: u64 = RandomAddress::domain("sound.material");

  /// Creates the sounds of `table` with `config`'s volumes.
  pub fn new(table: Arc<MaterialSoundTable>, config: MaterialSoundsConfig) -> Self {
    Self {
      table,
      config,
      last_steps: BTreeMap::new(),
    }
  }

  /// Returns the default cues of `contact`, drawing from `random`.
  fn choose(&mut self, contact: &MaterialContact, random: &mut RandomStream) -> Vec<SoundCue> {
    let Some(material) = contact.material else {
      return Vec::new();
    };
    let table: Arc<MaterialSoundTable> = Arc::clone(&self.table);
    let Some(set) = table.get(material) else {
      return Vec::new();
    };
    let (power, impact): (f32, Option<f32>) = match contact.kind {
      MaterialContactKind::Step { power } => (power, None),
      MaterialContactKind::Jump => (Self::JUMP_POWER, None),
      MaterialContactKind::Landing { speed } if speed > Self::HARD_LANDING_SPEED => {
        (Self::HARD_LANDING_POWER, Some(speed))
      }
      MaterialContactKind::Landing { .. } => (Self::SOFT_LANDING_POWER, None),
    };
    let position: Vec3 = contact.feet + Vec3::Y * Self::SOUND_HEIGHT;
    let cue = |kind: SoundCueKind, reference: &String, volume: f32| SoundCue {
      kind,
      reference: reference.clone(),
      object: contact.object,
      position,
      volume,
    };
    let mut cues: Vec<SoundCue> = Vec::new();

    if let Some(step) = self.pick_step(contact, set, random) {
      cues.push(cue(SoundCueKind::Footstep, &set.steps[step], power));
    }

    if let Some(speed) = impact
      && !set.collides.is_empty()
    {
      let index: u64 = random.below(set.collides.len() as u64);
      let volume: f32 = self.config.collide_min_volume
        + speed * (self.config.collide_max_volume - self.config.collide_min_volume) / Self::IMPACT_SPAN;

      if let Some(reference) = usize::try_from(index).ok().and_then(|index| set.collides.get(index)) {
        cues.push(cue(SoundCueKind::Impact, reference, volume));
      }
    }

    cues
  }

  /// Picks the step sound `contact`'s object makes on its material from `set`: any at first or on another material, then
  /// any but the last; `None` without a material or a step sound.
  fn pick_step(
    &mut self,
    contact: &MaterialContact,
    set: &MaterialSoundSet,
    random: &mut RandomStream,
  ) -> Option<usize> {
    let MaterialContact { object, material, .. } = *contact;
    let material: u16 = material?;
    let count: u64 = set.steps.len() as u64;

    if count == 0 {
      return None;
    }

    let sound: u64 = match self.last_steps.get(&object) {
      Some(last) if last.material == material && count > 1 => (last.sound as u64 + 1 + random.below(count - 1)) % count,
      _ => random.below(count),
    };
    let sound: usize = usize::try_from(sound).ok()?;

    self.last_steps.insert(object, LastStepSound { material, sound });

    Some(sound)
  }

  /// Returns the hook point deciding `kind`'s cues.
  const fn get_hook(kind: MaterialContactKind) -> HookPoint<SoundCueModifier> {
    match kind {
      MaterialContactKind::Step { .. } => SoundHooks::FOOTSTEP,
      MaterialContactKind::Jump => SoundHooks::JUMP,
      MaterialContactKind::Landing { .. } => SoundHooks::LANDING,
    }
  }
}

impl StateDigest for MaterialSounds {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Read from the tree at the game's start; no step writes it.
      table: _,
      config: _,
      last_steps,
    } = self;

    last_steps.digest(hasher);
  }
}

impl LoopSystem for MaterialSounds {
  /// No external commands: contacts come from the systems moving objects.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = MaterialSoundsContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Chooses each contact's cues in order, passes them through the kind's hook and hands on what it returns; a hook
  /// point never registered is a not found error, a game setup fault.
  fn step(&mut self, time: &LoopTime, context: MaterialSoundsContext<'_>) -> XrfResult<()> {
    let MaterialSoundsContext {
      seed,
      contacts,
      hooks,
      cues,
    } = context;
    let mut random: RandomStream = RandomStream::new(
      seed,
      RandomAddress {
        domain: Self::RANDOM_DOMAIN,
        step: time.tick,
        ..RandomAddress::default()
      },
    );

    for contact in contacts {
      let modify: Arc<SoundCueModifier> = hooks.get(&Self::get_hook(contact.kind))?;
      let chosen: Vec<SoundCue> = self.choose(contact, &mut random);

      cues.extend(modify(contact, chosen));
    }

    Ok(())
  }

  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    for released in lifecycle.get_released() {
      self.last_steps.remove(released);
    }
  }
}
