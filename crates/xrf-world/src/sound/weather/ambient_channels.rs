use std::f32::consts::TAU;
use std::time::Duration;

use xrf_collections::HashMap;
use xrf_math::glam::Vec3;

use crate::contract::sound::report::world_sound_channel_report::WorldSoundChannelReport;
use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::world_sound::WorldSound;
use crate::host::sound::world_sound_channel::WorldSoundChannel;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::sound_random::SoundRandom;
use crate::weather::weather_ambients::WeatherAmbients;

/// Seed of the channels' schedule, the same on every level open.
const SEED: u64 = 0xC4A7_7E15;

/// Height above the camera at which a channel's sound plays, in metres.
const HEIGHT: f32 = 10.0;

/// Sound channels of the weather's ambient, as `CGamePersistent::WeathersUpdate` plays them, indoors too.
///
/// Each channel plays one of its sounds at random around the camera, with the timing and distance of
/// `WorldSoundChannel`. Each update picks one of the two keyframes' ambients at random by the weather's blend weight.
pub(crate) struct AmbientChannels {
  /// Next start per channel index, `ambient_sound_next_time`, which stays when another ambient takes over.
  next: Vec<Option<Duration>>,
  /// Last play of each channel sound, replaced when the sound is picked again while playing.
  playing: HashMap<ChannelSound, u64>,
  /// Ambient played in the last update.
  ambient: Option<String>,
  random: SoundRandom,
}

/// Sound of a channel, by the channel's name and the sound's index in it.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct ChannelSound {
  channel: String,
  sound: usize,
}

impl Default for AmbientChannels {
  fn default() -> Self {
    Self {
      next: Vec::new(),
      playing: HashMap::new(),
      ambient: None,
      random: SoundRandom::new(SEED),
    }
  }
}

impl AmbientChannels {
  /// Advances the channels to `now` in the sound's time, around the camera at `eye` in engine space.
  pub(crate) fn update(
    &mut self,
    emitters: &mut SoundEmitters,
    level: &WorldLevelWeather,
    ambients: &WeatherAmbients,
    eye: Vec3,
    now: Duration,
  ) {
    let name: Option<&str> = if ambients.is_settled() {
      ambients.names[0].as_deref()
    } else {
      ambients.pick(self.random.fraction())
    };

    self.ambient = name.map(str::to_owned);

    let Some(ambient) = name.and_then(|name| level.ambients.get(name)) else {
      return;
    };

    if self.next.len() < ambient.sound_channels.len() {
      self.next.resize(ambient.sound_channels.len(), None);
    }

    for (index, channel_name) in ambient.sound_channels.iter().enumerate() {
      let Some(channel) = level.sound_channels.get(channel_name) else {
        continue;
      };

      match self.next[index] {
        None => self.next[index] = Some(now + Self::draw_period(&mut self.random, channel.period, 0)),
        Some(next) if now > next => {
          let sound_index: usize = self.random.index(channel.sounds.len());
          let Some(sound) = channel.sounds.get(sound_index) else {
            continue;
          };
          let position: Vec3 = self.draw_position(channel, eye);
          let key: ChannelSound = ChannelSound {
            channel: channel_name.clone(),
            sound: sound_index,
          };

          if let Some(previous) = self.playing.remove(&key) {
            emitters.stop(previous);
          }

          if let Some(id) = emitters.play(
            level.engine,
            SoundPlay::new(sound, WorldSoundKind::Channel, position.to_array(), now),
          ) {
            self.playing.insert(key, id);
          }

          self.next[index] =
            Some(now + Self::get_length(sound) + Self::draw_period(&mut self.random, channel.period, 2));
        }
        Some(_) => {}
      }
    }

    self.playing.retain(|_, id| emitters.is_playing(*id, now));
  }

  /// Returns the ambient played in the last update; `None` while the weather names none.
  pub(crate) fn get_ambient(&self) -> Option<&str> {
    self.ambient.as_deref()
  }

  /// Reports the wait of each channel of the last ambient until its next sound.
  pub(crate) fn report(&self, level: Option<&WorldLevelWeather>, now: Duration) -> Vec<WorldSoundChannelReport> {
    let Some(ambient) = level
      .zip(self.ambient.as_deref())
      .and_then(|(level, name)| level.ambients.get(name))
    else {
      return Vec::new();
    };

    ambient
      .sound_channels
      .iter()
      .enumerate()
      .map(|(index, channel)| WorldSoundChannelReport {
        channel: channel.clone(),
        wait: self
          .next
          .get(index)
          .copied()
          .flatten()
          .map_or(Duration::ZERO, |next| next.saturating_sub(now)),
      })
      .collect()
  }

  /// Draws a wait: `get_rnd_sound_first_time` with `first` at 0, `get_rnd_sound_time` with `first` at 2; zero when the
  /// range is empty.
  fn draw_period(random: &mut SoundRandom, period: [u32; 4], first: usize) -> Duration {
    let (least, most) = (period[first], period[first + 1]);

    if least < most {
      random.millis([least, most])
    } else {
      Duration::ZERO
    }
  }

  /// Draws a position at a random horizontal direction and distance from the camera, ten metres above it.
  fn draw_position(&mut self, channel: &WorldSoundChannel, eye: Vec3) -> Vec3 {
    let angle: f32 = self.random.between(0.0, TAU);
    let [near, far] = channel.distance;
    let distance: f32 = if near < far {
      self.random.between(near, far)
    } else {
      0.0
    };

    eye + Vec3::new(angle.cos() * distance, HEIGHT, angle.sin() * distance)
  }

  /// Returns the sound's length in whole milliseconds, `iFloor(get_length_sec() * 1000)`; zero for a missing file.
  fn get_length(sound: &WorldSound) -> Duration {
    sound.info.map_or(Duration::ZERO, |info| {
      Duration::from_millis(info.length.as_millis() as u64)
    })
  }
}
