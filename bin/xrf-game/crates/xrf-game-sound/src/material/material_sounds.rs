use xrf_game_contract::{SoundCue, SoundKind, SoundReference};
use xrf_game_loop::LoopTime;
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::contact::material_contact::MaterialContact;
use crate::contact::material_contact_kind::MaterialContactKind;
use crate::hooks::sound_hooks::SoundCueModifier;
use crate::material::last_step_sound::LastStepSound;
use crate::material::material_sound_set::MaterialSoundSet;
use crate::material::material_sound_table::MaterialSoundTable;
use crate::material::material_sounds_config::MaterialSoundsConfig;
use crate::material::material_sounds_context::MaterialSoundsContext;

/// Sounds of objects that meet materials, chosen in the loop so a replay chooses the same and scripts can change them.
///
/// A step plays one of the pair's step sounds, never the last one again (`material_sound::play_next`). X-Ray leaves
/// jumps and landings to scripts. Here a jump and a soft landing sound as a running step by default, and a hard landing
/// as a sprinting step with a collide sound at X-Ray's impact volume.
#[derive(Debug)]
pub struct MaterialSounds;

impl MaterialSounds {
  /// Step power of a jump, that of a running step.
  pub const JUMP_POWER: f32 = 0.9;

  /// Contact speed in m/s above which a landing is hard, as in X-Ray's landing state (`mcLanding`).
  pub const HARD_LANDING_SPEED: f32 = 4.0;

  /// Step power of a soft landing, that of a running step.
  pub const SOFT_LANDING_POWER: f32 = 0.9;

  /// Step power of a hard landing, that of a sprinting step.
  pub const HARD_LANDING_POWER: f32 = 1.3;

  /// Height above the feet at which a sound plays, in metres (`CStepManager::material_sound::play_next`).
  pub const SOUND_HEIGHT: f32 = 0.5;

  /// Span over which X-Ray scales the impact volume of a character's contact speed
  /// (`CharacterEffectPars::vel_cret_sound`, `sqrt(mass_limit) * default_l_limit`).
  const IMPACT_SPAN: f32 = 100.0 * 150.0 - 20.0;

  /// Random domain of a contact's sounds, with one stream for each contact.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("sound.material");

  /// Chooses the cues of each contact in order and emits what the hook of its kind returns.
  pub fn step(time: &LoopTime, context: MaterialSoundsContext<'_>) {
    let MaterialSoundsContext {
      table,
      config,
      last_steps,
      random,
      contacts,
      hooks,
      cues,
    } = context;

    for contact in contacts {
      let modify: &SoundCueModifier = hooks.get(contact.kind).get();
      let mut stream: RandomStream = random.next(Self::RANDOM_DOMAIN, contact.object, time.tick);
      let chosen: Vec<SoundCue> = Self::choose(table, config, contact, &mut *last_steps, time.tick, &mut stream);

      cues.extend(modify(contact, chosen));
    }
  }

  /// Returns the default cues of `contact` and records its step sound in `last_steps` at `tick`.
  fn choose(
    table: &MaterialSoundTable,
    config: &MaterialSoundsConfig,
    contact: &MaterialContact,
    last_steps: &mut Store<LastStepSound, Persistent>,
    tick: u64,
    random: &mut RandomStream,
  ) -> Vec<SoundCue> {
    let Some(material) = contact.material else {
      return Vec::new();
    };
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
    let cue = |kind: SoundKind, path: &String, volume: f32| SoundCue {
      kind,
      reference: SoundReference::Path(path.clone()),
      object: contact.object,
      position,
      volume,
    };
    let mut cues: Vec<SoundCue> = Vec::new();

    if let Some(step) = Self::pick_step(contact, set, last_steps, tick, random) {
      cues.push(cue(SoundKind::Step, &set.steps[step], power));
    }

    if let Some(speed) = impact
      && !set.collides.is_empty()
    {
      let index: u64 = random.below(set.collides.len() as u64);
      let volume: f32 =
        config.collide_min_volume + speed * (config.collide_max_volume - config.collide_min_volume) / Self::IMPACT_SPAN;

      if let Some(reference) = usize::try_from(index).ok().and_then(|index| set.collides.get(index)) {
        cues.push(cue(SoundKind::Collision, reference, volume));
      }
    }

    cues
  }

  /// Chooses a step sound of `set` for `contact` and records it in `last_steps` at `tick`.
  ///
  /// It is never the last one on the same material, when there are others. Returns `None` without a material or step
  /// sounds.
  fn pick_step(
    contact: &MaterialContact,
    set: &MaterialSoundSet,
    last_steps: &mut Store<LastStepSound, Persistent>,
    tick: u64,
    random: &mut RandomStream,
  ) -> Option<usize> {
    let MaterialContact { object, material, .. } = *contact;
    let material: u16 = material?;
    let count: u64 = set.steps.len() as u64;

    if count == 0 {
      return None;
    }

    let sound: u64 = match last_steps.get(object) {
      Some(last) if last.material == material && count > 1 => (last.sound as u64 + 1 + random.below(count - 1)) % count,
      _ => random.below(count),
    };
    let sound: usize = usize::try_from(sound).ok()?;

    last_steps.insert(object, LastStepSound { material, sound }, tick);

    Some(sound)
  }
}
