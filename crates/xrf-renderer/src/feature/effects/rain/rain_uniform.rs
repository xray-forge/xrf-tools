use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::RenderRainDropsMode;
use xrf_renderer_core::ShaderStruct;

use crate::feature::effects::rain::rain_fall::RainFall;
use crate::feature::effects::rain::rain_frame::RainFrame;

/// `drop_length` and `drop_width`; the width is half a streak's.
const STREAK_LENGTH: f32 = 5.0;
const STREAK_WIDTH: f32 = 0.3;

/// Narrowest and widest square the refractive drops fall over, in metres.
const ENHANCED_SQUARE: (f32, f32) = (5.0, 150.0);

/// Most rings of far cells around the near square, `FAR_RINGS_MOST` in `frame/rain.wgsl`.
const FAR_RINGS_MOST: u32 = 8;

/// Least scale of the refractive drops' rings, at which their waves still span a few of the rings' texels.
const RING_SIZE_LEAST: f32 = 0.5;

/// `drop_speed_min` and `drop_speed_max`, in metres per second.
const SPEED_MIN: f32 = 40.0;
const SPEED_MAX: f32 = 80.0;

/// `ssfx_rain_drops_setup`: drops at the heaviest rain. Its 2500 streaks carry two drops each, where each of ours
/// carries one. The extended engine's drops are also born again as they land, where a stateless fall waits out its
/// turn, about a quarter of it, so 6000 stand for its 5000.
const ENHANCED_DROPS: f32 = 6000.0;

/// Share of landing drops that splash: half of the extended engine's 2500, as in `CEffect_Rain::Hit`, among the 6000.
const ENHANCED_SPLASHING: f32 = 0.21;

/// `ssfx_rain_1`'s half width and speed scale, and the length of a one-drop streak, that of each of the two drops on
/// its 2 m streaks: a drop's fall over a frame's exposure, a few tenths of a metre at these speeds.
const ENHANCED_LENGTH: f32 = 0.55;
const ENHANCED_WIDTH: f32 = 0.1;
const ENHANCED_SPEED: f32 = 0.6;

/// Cover, brightness, refraction and reflection of `ssfx_rain_2`.
///
/// Refraction and reflection are a modpack's MCM values. The cover is well below its 0.65, as a motion-blurred drop's
/// is. The brightness is the share of the light a drop scatters (0.205 of the hemisphere added), low enough that rain
/// does not draw the eye.
const ENHANCED_LOOK: Vec4 = Vec4::new(0.35, 0.2, 1.2, 0.5);

/// Look of the refractive splash: the cover of the light it scatters, how far its map bends the ground through the
/// distortion target (scaled by `def_distort` in the window pass), unused, and the share of landings that splash.
const ENHANCED_SPLASH_LOOK: Vec4 = Vec4::new(0.08, 0.5, 0.0, ENHANCED_SPLASHING);

/// `Rain` uniform of `shaders/frame/rain.wgsl`, set up as in `dxRainRender::Render`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Rain")]
pub(crate) struct RainUniform {
  /// `rain_color`, then `factor / 2 + .5`, which scales the streaks' length and the engine streaks' cover.
  pub color: Vec4,
  /// Direction of the fall in renderer space, then the widest angle in radians a drop strays from it, scattered as by
  /// the extended engine's `random_dir` call.
  pub axis: Vec4,
  /// Cover's centre in `x` and `z`, its half width and the height it is seen from, then its texels across and the
  /// metres it reaches down, the rest unused.
  pub window: Vec4,
  pub cover_shape: Vec4,
  /// Window of the level water's map, laid out as the cover's, and the shape it shares with the level surface's. The
  /// refractive drops land on it; 0 without it and for the engine's streaks.
  pub water: Vec4,
  pub water_shape: Vec4,
  /// Window of the level surface's map, whose lowest heights tell a refractive drop landing on foliage; 0 without it.
  pub surface: Vec4,
  /// Height over the eye at which a drop starts, the farthest it falls, and the side of the square its columns repeat
  /// over, all in metres, then the scale of the refractive drops' rings.
  pub fall: Vec4,
  /// Length of a drop at the heaviest rain and half its width, then its slowest and fastest speed in metres per second.
  pub streak: Vec4,
  /// Look of the refractive drops: cover, share of the light they scatter, refraction and reflection. Then that of the
  /// splashes: cover of the light they scatter, bend of the ground, unused, and share of landings that splash.
  pub look: Vec4,
  pub splash_look: Vec4,
  /// Offset of the drops' square from the eye in `x` and `z`, then the size in texels of the image the refractive
  /// streaks draw over.
  pub aim: Vec4,
  /// Display parameters of the frame (`DisplayMode::get_display`). The streaks and the engine's splashes, painted for
  /// the engine's display, enter the scene through them, and the engine's pipelines bind no lighting to read them from.
  pub display: Vec4,
  /// Number of drops drawn.
  pub count: u32,
  /// Clock of the rain in seconds, advanced at its pace and wrapped within `CLOCK_PERIOD`.
  pub time: f32,
  /// Number of indices in the splash's model.
  pub splash_indices: u32,
  /// 1 for the refractive drops, which differ in look and in where they land.
  pub is_refractive: u32,
  /// Speed of the rain's clock against real time, set by the wind (`RainFall::pace`).
  pub pace: f32,
  /// Side in metres of the near square, over which the refractive drops' rings wrap.
  pub near: f32,
  /// Number of leading drops that fall in the near square, the only ones that ring and splash. The rest fall in far
  /// cells.
  pub near_count: u32,
  pub _pad: f32,
}

impl RainUniform {
  /// `max_desired_items`: streaks at the heaviest rain. `RainFall::share` scales them for lighter rain.
  pub(crate) const STREAKS: u32 = 2500;
  /// Period of the rain's clock in seconds, a whole number of repeats of the wet surfaces' splashes, flows and ripples
  /// (`WetUniform::time`). Each drop starts a new fall at the wrap, as it does every second or two anyway.
  pub(crate) const CLOCK_PERIOD: f64 = 2000.0;

  /// Creates the rain of one `frame`, falling by its `RainFall` and drawn by its drop mode.
  pub(crate) fn new(frame: RainFrame<'_>) -> Self {
    let fall: RainFall = RainFall::new(&frame);
    let RainFrame {
      rain,
      drops,
      window,
      cover_shape,
      splash_indices,
      ..
    } = frame;
    let density: f32 = rain.density.clamp(0.0, 1.0);
    let base: Self = Self {
      color: rain.color.clamp(Vec3::ZERO, Vec3::ONE).extend(density / 2.0 + 0.5),
      axis: fall.axis.extend(fall.stray),
      window,
      cover_shape,
      fall: Vec4::new(fall.source_offset, fall.max_distance, fall.side, 0.0),
      aim: fall.aim.extend(0.0).extend(0.0),
      splash_indices,
      pace: fall.pace,
      near: fall.side,
      ..Default::default()
    };

    match drops {
      RenderRainDropsMode::Streaks => {
        let count: u32 = fall.get_count(Self::STREAKS as f32);

        Self {
          streak: Vec4::new(STREAK_LENGTH, STREAK_WIDTH, SPEED_MIN, SPEED_MAX),
          count,
          near_count: count,
          ..base
        }
      }
      RenderRainDropsMode::RefractiveDrops => {
        let count: u32 = fall.get_count(ENHANCED_DROPS);

        Self {
          streak: Vec4::new(
            ENHANCED_LENGTH,
            ENHANCED_WIDTH,
            SPEED_MIN * ENHANCED_SPEED,
            SPEED_MAX * ENHANCED_SPEED,
          ),
          look: ENHANCED_LOOK,
          splash_look: ENHANCED_SPLASH_LOOK,
          count,
          near_count: count,
          is_refractive: 1,
          ..base
        }
      }
    }
  }

  /// Returns the side in metres of the tile the refractive drops' rings wrap over, or 0 for the engine's streaks or
  /// without the level water's map to land on.
  pub(crate) fn get_rings(&self) -> f32 {
    match self.is_refractive != 0 && self.water.z > 0.0 {
      false => 0.0,
      true => self.near,
    }
  }

  /// Returns this rain with its refractive drops falling over a square `side` metres across, as `far_drop` in
  /// `frame/rain.wgsl` places them. The engine's streaks stay unchanged.
  pub(crate) fn squared(self, side: f32) -> Self {
    if self.is_refractive == 0 {
      return self;
    }

    let side: f32 = side.clamp(ENHANCED_SQUARE.0, ENHANCED_SQUARE.1);
    let near: f32 = side.min(RainFall::SIDE);
    let near_count: u32 = (self.count as f32 * (near / RainFall::SIDE).powi(2)).round() as u32;
    let rings: u32 = ((side - near) / (2.0 * near)).ceil() as u32;

    debug_assert!(rings <= FAR_RINGS_MOST, "{rings} rings of far cells");

    let far_count: u32 = (1..=rings)
      .map(|k| 8 * k * ((near_count as f32 / (4 * k * k) as f32 + 0.5).floor() as u32).max(1))
      .sum::<u32>()
      + if rings > 0 { near_count } else { 0 };

    Self {
      fall: Vec4::new(self.fall.x, self.fall.y, side, self.fall.w),
      count: near_count + far_count,
      near,
      near_count,
      ..self
    }
  }

  /// Returns this rain with its refractive drops' rings scaled by `size`, at least `RING_SIZE_LEAST`.
  pub(crate) fn ringed(self, size: f32) -> Self {
    Self {
      fall: self.fall.truncate().extend(size.max(RING_SIZE_LEAST)),
      ..self
    }
  }

  /// Returns this rain over an image of the given size in texels, on which the refractive streaks place themselves.
  pub(crate) fn over(self, (width, height): (u32, u32)) -> Self {
    Self {
      aim: Vec4::new(self.aim.x, self.aim.y, width as f32, height as f32),
      ..self
    }
  }

  /// Returns this rain with its eased clock `time`, `pace` and fall `axis`.
  pub(crate) fn clocked(self, time: f32, pace: f32, axis: Vec3) -> Self {
    Self {
      time,
      pace,
      axis: axis.extend(self.axis.w),
      ..self
    }
  }
}
