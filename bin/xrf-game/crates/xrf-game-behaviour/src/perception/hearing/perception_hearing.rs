use xrf_game_objects::ObjectRecord;
use xrf_game_world::{Online, Store};

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::hearing::heard_sound::HeardSound;
use crate::perception::hearing::listener::Listener;
use crate::perception::perception::Perception;
use crate::perception::perception_context::PerceptionContext;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

impl Perception {
  /// Metres a sound must carry to be heard at all (`CSoundRender_Emitter::Event_Propagade`).
  const MIN_SOUND_RANGE: f32 = 0.1;

  /// Returns what each living online creature but the player hears at `tick` of the sounds other creatures make, in the
  /// sounds' order and then the creatures', remembering nothing. A sound carries its range, shorter when played quieter
  /// than its own volume, and fades evenly to it (`IGame_Level::SoundEvent_Register`); one that does not read carries
  /// nowhere. Walls muffle nothing.
  pub(crate) fn hear<'a>(tick: u64, context: &mut PerceptionContext<'a>) -> Vec<HeardSound<'a>> {
    let mut heard: Vec<HeardSound<'a>> = Vec::new();

    if context.cues.is_empty() {
      return heard;
    }

    let listeners: Vec<Listener<'a>> = Self::gather_listeners(context);

    for cue in context.cues {
      let Some(maker): Option<&ObjectRecord> = context
        .objects
        .get_records()
        .get(cue.object)
        .filter(|_| context.objects.get_creatures().contains(cue.object))
      else {
        continue;
      };
      let Ok(range): Result<f32, &str> = context.sound_ranges.find_or_read(&cue.reference) else {
        continue;
      };
      let reach: f32 = range * cue.volume.min(1.0);

      if reach < Self::MIN_SOUND_RANGE {
        continue;
      }

      for listener in listeners.iter().filter(|listener| listener.id != cue.object) {
        let distance: f32 = listener.position.distance(cue.position);
        let strength: f32 = (1.0 - distance / range) * cue.volume;

        // A sound wholly faded is no sound, whatever a monster makes of a shot.
        if distance > reach || strength <= 0.0 {
          continue;
        }

        if let Some(strength) = listener.perception.hearing.weigh(cue.kind, distance, strength) {
          heard.push(HeardSound {
            listener: *listener,
            stimulus: Stimulus {
              subject: cue.object,
              sense: Sense::Sound(cue.kind),
              tick,
              position: maker.position,
              strength,
            },
          });
        }
      }
    }

    heard
  }

  /// Has each listener of `heard` remember what it heard, up to the count of sounds it keeps.
  pub(crate) fn remember_heard(heard: &[HeardSound<'_>], memories: &mut Store<CreatureMemory, Online>) {
    for HeardSound { listener, stimulus } in heard {
      Self::remember(listener.id, *stimulus, listener.perception.memory.sounds, memories);
    }
  }

  /// Returns every living online creature but the player that notices anything, in id order. Most online objects are no
  /// creatures, so they are walked once for all the tick's sounds.
  fn gather_listeners<'a>(context: &PerceptionContext<'a>) -> Vec<Listener<'a>> {
    let PerceptionContext {
      definitions,
      objects,
      player,
      ..
    } = *context;

    objects
      .get_online()
      .iter()
      .filter(|(id, _)| *id != player && objects.is_alive(*id))
      .filter_map(|(id, _)| {
        let record: &ObjectRecord = objects.get_records().get(id)?;

        Some(Listener {
          id,
          position: record.position,
          perception: definitions.get(&record.section)?,
        })
      })
      .collect()
  }
}
