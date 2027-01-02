use std::time::Duration;

use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::level::world_zone_sound::WorldZoneSound;
use crate::host::sound::world_sound::WorldSound;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::schedule::zone_states::ZoneStates;

/// Sounds of a level's zones, as `CCustomZone` plays them.
///
/// A zone's `idle_sound` loops with its idle (`PlayIdleParticles`, `StopIdleParticles`), and a torrid zone's follows
/// its motion. A campfire's idle sound passes the gates of its turn, and its `disabled_sound` loops while it is out
/// (`CZoneCampfire`).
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

  /// Iterates the records in the spawn's order.
  pub(crate) fn iter_records(&self) -> impl Iterator<Item = &WorldZoneSound> {
    self.zones.iter().map(|zone| &zone.record)
  }

  /// Advances every zone's sounds to `now` in the sound's time, by the zone states in `states`.
  pub(crate) fn update(
    &mut self,
    emitters: &mut SoundEmitters,
    engine: XrayEngine,
    states: &mut dyn ZoneStates,
    now: Duration,
  ) {
    for zone in &mut self.zones {
      let record: &WorldZoneSound = &zone.record;
      let pose: Option<ObjectMotionPose> = record.motion.as_deref().and_then(|motion| states.get_pose(motion));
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
      // The engine stops the sound at once; here it fades out over 0.1 seconds, which avoids a click.
      let stop = |emitters: &mut SoundEmitters, playing: &mut Option<u64>| {
        if let Some(id) = playing.take() {
          emitters.stop_deferred(id, now);
        }
      };

      if record.is_campfire {
        let campfire: CampfireFrame = states.get_campfire(record.id);

        // `GoDisabledState` loops the disabled sound from the moment the fire goes out; `GoEnabledState` stops it.
        if campfire.is_lit {
          stop(emitters, &mut zone.disabled);
        } else {
          start(emitters, &mut zone.disabled, record.disabled.as_ref());
        }

        // A turn gates the idle sound as it does the particles. A campfire that is out is disabled, so it ignores slow
        // mode.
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

      // `CTorridZone::shedule_Update` moves the zone's sounds with it.
      for id in [zone.idle, zone.disabled].into_iter().flatten() {
        emitters.set_position(id, place.to_array(), velocity.to_array());
      }
    }
  }
}
