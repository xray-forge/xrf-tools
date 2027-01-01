use std::f32::consts::{PI, TAU};
use std::time::Duration;

use xrf_environment::{ThunderboltSettingsKey, WeatherMix};
use xrf_math::glam::Vec3;
use xrf_math::{EPS_L, EPS_S};
use xrf_renderer_contract::{EngineSpace, RenderLightningGlow, RenderLightningStrike, get_interpolated_color};

use crate::host::weather::world_thunderbolt::WorldThunderbolt;
use crate::host::weather::world_thunderbolt_settings::WorldThunderboltSettings;
use crate::host::weather::world_thunderbolts::WorldThunderbolts;
use crate::random_generator::RandomGenerator;
use crate::weather::thunder::strike_thunder::StrikeThunder;
use crate::weather::thunder::thunder_flash::ThunderFlash;
use crate::weather::thunder::thunder_play::ThunderPlay;

/// Real seconds between a strike and an immediate second one, `EPS_L`.
const SECOND_DELAY: f32 = EPS_L;

/// Longest real step of a strike, so a view shown again after a while does not skip one.
const LONGEST_STEP: Duration = Duration::from_secs(1);

/// Strike in progress, in engine space.
struct Strike {
  bolt: WorldThunderbolt,
  /// Total and elapsed duration, in real seconds.
  life: f32,
  time: f32,
  /// Rows of `current_xform`: the axes scaled by the bolt's length.
  axes: [Vec3; 3],
  /// Top of the bolt, where it strikes from.
  position: Vec3,
  /// Middle of the bolt, `lightning_center`.
  center: Vec3,
  /// Length of the bolt down to the ground, `lightning_size`.
  size: f32,
  /// Direction from the bolt to the view.
  direction: Vec3,
}

/// Thunder of the weather, as `CEffect_Thunderbolt` plays it.
///
/// While the weather names a collection, a random bolt of it strikes every period, across the sky from the sun at the
/// far plane, down to the ground. It runs on real time like the engine's global time, so bolts strike on a paused clock
/// too.
pub(crate) struct WeatherThunder {
  random: RandomGenerator,
  /// Whether thunder was active last frame, `bEnabled`.
  is_enabled: bool,
  /// Time of the next strike, on the thunder's real clock.
  next: Duration,
  strike: Option<Strike>,
  advanced_at: Option<Duration>,
  /// Strikes with thunder that were not taken yet.
  thunders: Vec<StrikeThunder>,
}

impl WeatherThunder {
  pub(crate) fn new(seed: u64) -> Self {
    Self {
      random: RandomGenerator::new(seed),
      is_enabled: false,
      next: Duration::ZERO,
      strike: None,
      advanced_at: None,
      thunders: Vec::new(),
    }
  }

  /// Takes the strikes that thundered since the last call.
  pub(crate) fn take_thunders(&mut self) -> std::vec::Drain<'_, StrikeThunder> {
    self.thunders.drain(..)
  }

  /// Clears the strike in progress and the schedule, for a new weather.
  pub(crate) fn reset(&mut self) {
    self.is_enabled = false;
    self.strike = None;
    self.advanced_at = None;
    self.thunders.clear();
  }

  /// Schedules strikes while the weather names a collection and `play` allows them, starts a due one, and advances the
  /// one in progress (`OnFrame`).
  ///
  /// `now` is on the thunder's real clock and `view` in engine space. Returns `None` when no strike is in progress.
  pub(crate) fn advance(
    &mut self,
    thunderbolts: &WorldThunderbolts,
    mix: &WeatherMix,
    play: ThunderPlay,
    now: Duration,
    view: Vec3,
  ) -> Option<ThunderFlash> {
    let step: f32 = self
      .advanced_at
      .map_or(0.0, |at| now.saturating_sub(at).min(LONGEST_STEP).as_secs_f32());
    let palette: Vec<(&String, &WorldThunderbolt)> = match play {
      ThunderPlay::Striking => Self::list_palette(thunderbolts, mix),
      ThunderPlay::Held => Vec::new(),
    };
    let settings: Option<WorldThunderboltSettings> = thunderbolts.settings;
    let is_striking: bool = !palette.is_empty() && settings.is_some();

    self.advanced_at = Some(now);

    if self.is_enabled != is_striking {
      let period: f32 = mix.thunderbolt_period;

      self.is_enabled = is_striking;
      self.next = Self::get_moment(now, period + self.random.between(-period * 0.5, period * 0.5));
    } else if let Some(settings) = settings.filter(|_| is_striking && now > self.next && self.strike.is_none()) {
      self.strike = Some(self.bolt(&palette, &settings, mix, now, view));
    }

    let strike: &mut Strike = self.strike.as_mut()?;
    // The engine ends the strike before it steps the time, but still lights this frame.
    let is_over: bool = strike.time > strike.life;

    strike.time += step;

    let flash: ThunderFlash = Self::roll_flash(strike, thunderbolts, &mut self.random);

    if is_over {
      self.strike = None;
    }

    Some(flash)
  }

  /// Starts a strike: sets its place and duration, and the time of the next one (`Bolt`).
  fn bolt(
    &mut self,
    palette: &[(&String, &WorldThunderbolt)],
    settings: &WorldThunderboltSettings,
    mix: &WeatherMix,
    now: Duration,
    view: Vec3,
  ) -> Strike {
    let random: &mut RandomGenerator = &mut self.random;
    let lasting: f32 = mix.thunderbolt_duration;
    let life: f32 = lasting + random.between(-lasting * 0.5, lasting * 0.5);
    let (name, bolt) = palette[((random.next_fraction() * palette.len() as f32) as usize).min(palette.len() - 1)];
    let sun_heading: f32 = Self::get_heading(Vec3::from(mix.sun_direction));
    let far: f32 = mix.far_plane;
    let period: f32 = mix.thunderbolt_period;
    let altitude: f32 = random.between(settings.altitude[0], settings.altitude[1]);
    let longitude: f32 = random.between(
      sun_heading - settings.delta_longitude + PI,
      sun_heading + settings.delta_longitude + PI,
    );
    let distance: f32 = random.between(
      far * settings.min_distance,
      far * ThunderboltSettingsKey::MAX_DIST_FACTOR,
    );
    let toward: Vec3 = Self::get_direction(longitude, altitude);
    let position: Vec3 = view + toward * distance;
    let deviation: Vec3 = Vec3::new(
      random.between(-settings.tilt, settings.tilt),
      random.between(0.0, TAU),
      random.between(-settings.tilt, settings.tilt),
    );
    // `setXYZi` is `setHPB(-y, -x, -z)`; the light falls along the matrix's second axis.
    let [i, j, k] = Self::get_rotation_rows(-deviation.y, -deviation.x, -deviation.z);
    let down: Vec3 = -j;
    let size: f32 = Self::get_ground_distance(position, down, far * 2.0);

    // A strike followed at once by a second one is silent; any other thunders.
    if random.next_fraction() < settings.second_probability {
      self.next = Self::get_moment(now, lasting + SECOND_DELAY);
    } else {
      self.next = Self::get_moment(now, period + random.between(-period * 0.3, period * 0.3));
      self.thunders.push(StrikeThunder {
        bolt: name.clone(),
        position,
        distance,
      });
    }

    Strike {
      bolt: *bolt,
      life,
      time: 0.0,
      axes: [i * size, j * size, k * size],
      position,
      center: position + down * (size * 0.5),
      size,
      direction: -toward,
    }
  }

  fn roll_flash(strike: &Strike, thunderbolts: &WorldThunderbolts, random: &mut RandomGenerator) -> ThunderFlash {
    let progress: f32 = if strike.life > 0.0 {
      strike.time / strike.life
    } else {
      1.0
    };
    let phase: f32 = (1.5 * progress).clamp(0.0, 1.0);
    let bolt: &WorldThunderbolt = &strike.bolt;
    // `CalculateRGB` with the frame rate set to the frame count plays the whole animation over the strike's life.
    let color: Vec3 = bolt
      .color
      .and_then(|index| thunderbolts.animators.get(index))
      .map_or(Vec3::ZERO, |animator| {
        get_interpolated_color(
          animator,
          (progress.rem_euclid(1.0) * animator.frame_count as f32).floor(),
        )
      });
    let opacity: f32 = bolt.opacity * phase;
    let [i, j, k] = strike.axes;
    let size: f32 = strike.size;

    ThunderFlash {
      color: (color / 255.0).clamp(Vec3::ZERO, Vec3::ONE),
      direction: EngineSpace::mirror(strike.direction),
      strike: RenderLightningStrike {
        bolt: bolt.drawn,
        // The model's `z` is negated into renderer space with its mesh, so its third axis flips as well.
        axes: [EngineSpace::mirror(i), EngineSpace::mirror(j), -EngineSpace::mirror(k)],
        position: EngineSpace::mirror(strike.position),
        shift: if phase > 0.5 {
          ((random.next_fraction() * 2.0) as u32).min(1) as f32 * 0.5
        } else {
          phase * 0.5
        },
        top: RenderLightningGlow {
          position: EngineSpace::mirror(strike.position),
          extent: bolt.top_radius.map(|radius| radius * size),
          opacity,
        },
        center: RenderLightningGlow {
          position: EngineSpace::mirror(strike.center),
          extent: bolt.center_radius.map(|radius| radius * size),
          opacity,
        },
      },
    }
  }

  /// Returns the time `seconds` after `now`, or before it when negative; a value that is not a number never comes.
  fn get_moment(now: Duration, seconds: f32) -> Duration {
    if seconds.is_nan() {
      Duration::MAX
    } else if seconds >= 0.0 {
      Duration::try_from_secs_f32(seconds).map_or(Duration::MAX, |ahead| now.saturating_add(ahead))
    } else {
      Duration::try_from_secs_f32(-seconds).map_or(Duration::ZERO, |behind| now.saturating_sub(behind))
    }
  }

  /// Lists the bolts the game has of the collection the weather names; empty without a collection.
  fn list_palette<'a>(
    thunderbolts: &'a WorldThunderbolts,
    mix: &WeatherMix,
  ) -> Vec<(&'a String, &'a WorldThunderbolt)> {
    mix
      .thunderbolt_collection
      .as_ref()
      .and_then(|collection| thunderbolts.collections.get(collection))
      .map_or_else(Vec::new, |names| {
        names
          .iter()
          .filter_map(|name| thunderbolts.bolts.get_key_value(name))
          .collect()
      })
  }

  /// Returns the direction of a heading and a pitch in engine space, `Fvector::setHP`.
  fn get_direction(heading: f32, pitch: f32) -> Vec3 {
    Vec3::new(-pitch.cos() * heading.sin(), pitch.sin(), pitch.cos() * heading.cos())
  }

  /// Returns the heading of a direction, as `Fvector::getHP`; zero when it points straight up or down.
  fn get_heading(direction: Vec3) -> f32 {
    if direction.x.abs() < EPS_S && direction.z.abs() < EPS_S {
      0.0
    } else {
      (-direction.x).atan2(direction.z)
    }
  }

  /// Returns the first three rows of `Fmatrix::setHPB`.
  fn get_rotation_rows(h: f32, p: f32, b: f32) -> [Vec3; 3] {
    let (sh, ch, sp, cp, sb, cb) = (h.sin(), h.cos(), p.sin(), p.cos(), b.sin(), b.cos());
    let (cc, cs, sc, ss) = (ch * cb, ch * sb, sh * cb, sh * sb);

    [
      Vec3::new(cc - sp * ss, -cp * sb, sp * cs + sc),
      Vec3::new(sp * sc + cs, cp * cb, ss - sp * cc),
      Vec3::new(-cp * sh, sp, cp * ch),
    ]
  }

  /// Returns the distance along the bolt to the ground plane `y = 0`, or `range` when it is not reached within it.
  ///
  /// It replaces `RayPick`, since the level's geometry is not available here.
  fn get_ground_distance(from: Vec3, down: Vec3, range: f32) -> f32 {
    if down.y.abs() < 1e-6 {
      return range;
    }

    let distance: f32 = -from.y / down.y;

    if (0.0..=range).contains(&distance) {
      distance
    } else {
      range
    }
  }
}
