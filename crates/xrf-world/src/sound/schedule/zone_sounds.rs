use std::time::Duration;

use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderMotionPose;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::level::world_zone_sound::WorldZoneSound;
use crate::host::sound::world_sound::WorldSound;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::schedule::zone_states::ZoneStates;

/// A level's zones' sounds as `CCustomZone` plays them: its `idle_sound` looped with its idle (`PlayIdleParticles`,
/// `StopIdleParticles`), a torrid zone's following its motion, and a campfire's idle through its turn's gates and its
/// `disabled_sound` looped while it is out (`CZoneCampfire`).
pub(crate) struct ZoneSounds {
  zones: Vec<ZoneSound>,
}

struct ZoneSound {
  record: WorldZoneSound,
  idle: Option<u64>,
  disabled: Option<u64>,
}

impl ZoneSounds {
  pub(crate) fn new(records: Vec<WorldZoneSound>) -> Self {
    Self {
      zones: records
        .into_iter()
        .map(|record| ZoneSound {
          record,
          idle: None,
          disabled: None,
        })
        .collect(),
    }
  }

  /// The records, in the spawn's order.
  pub(crate) fn iter_records(&self) -> impl Iterator<Item = &WorldZoneSound> {
    self.zones.iter().map(|zone| &zone.record)
  }

  /// Plays each on to `now`, the level's clock, as `states` stand its zones.
  pub(crate) fn update(
    &mut self,
    emitters: &mut SoundEmitters,
    engine: XrayEngine,
    states: &mut dyn ZoneStates,
    now: Duration,
  ) {
    for zone in &mut self.zones {
      let record: &WorldZoneSound = &zone.record;
      let pose: Option<RenderMotionPose> = record.motion.as_deref().and_then(|motion| states.get_pose(motion));
      let place: Vec3 = pose.map_or(Vec3::from(record.position), |pose| pose.transform.w_axis.truncate());
      let velocity: Vec3 = pose.map_or(Vec3::ZERO, |pose| pose.velocity);
      let is_idle_stopped: bool = states.is_idle_stopped(record.id);
      let kind: WorldSoundKind = record.get_kind();
      let start = |emitters: &mut SoundEmitters, playing: &mut Option<u64>, sound: Option<&WorldSound>| {
        if let Some(sound) = sound
          && !playing.is_some_and(|id| emitters.is_playing(id, now))
        {
          *playing = emitters.play(
            engine,
            SoundPlay {
              is_looped: true,
              object: record.object,
              ..SoundPlay::new(sound, kind, place.to_array(), now)
            },
          );
        }
      };
      // The engines stop it at once; it fades out over a tenth of a second here, which ends it as soon without a click.
      let stop = |emitters: &mut SoundEmitters, playing: &mut Option<u64>| {
        if let Some(id) = playing.take() {
          emitters.stop_deferred(id, now);
        }
      };

      if record.is_campfire {
        let campfire: CampfireFrame = states.get_campfire(record.id);

        // `GoDisabledState` loops the disabled sound from the moment it goes out; `GoEnabledState` stops it.
        if campfire.is_lit {
          stop(emitters, &mut zone.disabled);
        } else {
          start(emitters, &mut zone.disabled, record.disabled.as_ref());
        }

        // A turn holds the idle as it holds the particles; an out campfire takes no far switch, being disabled.
        if campfire.is_lit && !is_idle_stopped {
          if campfire.can_play_idle {
            start(emitters, &mut zone.idle, record.idle.as_ref());
          }
        } else if campfire.can_stop_idle {
          stop(emitters, &mut zone.idle);
        }
      } else if is_idle_stopped {
        stop(emitters, &mut zone.idle);
      } else {
        start(emitters, &mut zone.idle, record.idle.as_ref());
      }

      // `CTorridZone::shedule_Update` moves what it plays with it.
      for id in [zone.idle, zone.disabled].into_iter().flatten() {
        emitters.set_position(id, place.to_array(), velocity.to_array());
      }
    }
  }
}
