use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{RenderGrassBender, RenderGrassBendingSettings};
use xrf_renderer_core::ShaderStruct;

use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;

/// Rows of [`GrassWindUniform::benders`]: a place and a direction a slot, the camera's slot first.
const BENDER_ROWS: usize = (RenderGrassBender::LIMIT + 1) * 2;

/// Sway and bend of the grass this frame, as `shaders/grass/tuft.wgsl` reads it.
///
/// Each of the two waves has a lean across the ground and a direction with its phase in `w`, both over a turn, in the
/// engine's space. The benders are in renderer space.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassWind")]
pub(crate) struct GrassWindUniform {
  /// `dir1` and `dir2`.
  pub wind_1: Vec4,
  pub wind_2: Vec4,
  pub wave_1: Vec4,
  pub wave_2: Vec4,
  /// The same four of the previous frame, for a tuft's motion.
  pub previous_wind_1: Vec4,
  pub previous_wind_2: Vec4,
  pub previous_wave_1: Vec4,
  pub previous_wave_2: Vec4,
  /// Flow-field foliage motion (`FoliageWindValues`): the wind, the grass's and trees' strengths, the fields' drift in
  /// this frame and the last, and the last frame's wind.
  pub foliage_wind: Vec4,
  pub foliage_grass: Vec4,
  pub foliage_trees: Vec4,
  pub foliage_anim: Vec4,
  pub foliage_previous_anim: Vec4,
  pub foliage_flora: Vec4,
  pub foliage_previous_wind: Vec4,
  /// Gusts of this frame and of the last.
  pub foliage_gusts: Vec4,
  pub foliage_previous_gusts: Vec4,
  /// `x` is 1 where a tuft stands along its ground's normal instead of straight up.
  pub alignment: Vec4,
  /// Benders in renderer space, as Screen Space Shaders' `benders_pos` holds them, two rows a slot with the camera's
  /// first: the place with its reach in `w`, at most 0 for the settings' radius, then the direction with its strength
  /// in `w`. A `y` under -1 pushes every way.
  pub benders: [Vec4; BENDER_ROWS],
  /// Benders of the previous frame, for a bent tuft's motion (`benders_prevpos`).
  pub previous_benders: [Vec4; BENDER_ROWS],
  /// `benders_setup`: the radius, sideways and downward strengths of a bender without its own reach, then the number of
  /// slots in use, the camera's included, 0 where the grass is not bent.
  pub bending: Vec4,
  /// Setup of the previous frame, so its bend covers its own slots.
  pub previous_bending: Vec4,
}

impl GrassWindUniform {
  /// Direction that pushes every way with no strength, as `GrassBendersReset` leaves a slot (`0, -99, 0`).
  const EVERY_WAY: Vec4 = Vec4::new(0.0, -99.0, 0.0, 0.0);

  /// Returns this sway with `before` as its previous frame, or itself for a first frame.
  pub(crate) fn following(mut self, before: Option<&Self>) -> Self {
    let before: Self = before.copied().unwrap_or(self);

    self.previous_wind_1 = before.wind_1;
    self.previous_wind_2 = before.wind_2;
    self.previous_wave_1 = before.wave_1;
    self.previous_wave_2 = before.wave_2;
    self
  }

  /// Returns this sway with the flow-field foliage motion's values.
  pub(crate) fn with_foliage(mut self, foliage: &FoliageWindValues) -> Self {
    self.foliage_wind = foliage.wind;
    self.foliage_grass = foliage.grass;
    self.foliage_trees = foliage.trees;
    self.foliage_anim = foliage.grass_anim;
    self.foliage_previous_anim = foliage.previous_grass_anim;
    self.foliage_flora = foliage.flora;
    self.foliage_previous_wind = foliage.previous_wind;
    self.foliage_gusts = foliage.gusts;
    self.foliage_previous_gusts = foliage.previous_gusts;
    self
  }

  /// Returns this sway with tufts standing along their ground's normal where `is_aligned`.
  pub(crate) fn with_alignment(mut self, is_aligned: bool) -> Self {
    self.alignment = Vec4::new(f32::from(u8::from(is_aligned)), 0.0, 0.0, 0.0);
    self
  }

  /// Returns this sway bent by the camera at `eye` and by the first [`RenderGrassBender::LIMIT`] of `benders`, as
  /// `CDetailManager::hw_Render_dump` fills `benders_pos`.
  ///
  /// The previous bend comes from `before`, or is this one for a first frame. Unused slots get a bender without
  /// strength.
  pub(crate) fn with_bending(
    mut self,
    (settings, eye, benders): (&RenderGrassBendingSettings, Vec3, &[RenderGrassBender]),
    before: Option<&Self>,
  ) -> Self {
    // Only slots in use are looped over, unlike in Screen Space Shaders, which loops over every slot the settings
    // allow.
    let count: usize = if settings.is_enabled {
      benders.len().min(RenderGrassBender::LIMIT)
    } else {
      0
    };
    let camera: RenderGrassBender = RenderGrassBender {
      position: eye,
      direction: None,
      reach: None,
      strength: if settings.is_camera_bending { 1.0 } else { 0.0 },
    };

    self.benders = std::array::from_fn(|row| if row % 2 == 0 { Vec4::ZERO } else { Self::EVERY_WAY });

    for (slot, bender) in std::iter::once(&camera).chain(benders.iter().take(count)).enumerate() {
      self.benders[slot * 2] = bender.position.extend(bender.reach.unwrap_or(-1.0));
      self.benders[slot * 2 + 1] = bender
        .direction
        .map_or(Self::EVERY_WAY, |direction| direction.extend(0.0))
        .with_w(bender.strength);
    }

    self.bending = Vec4::new(
      settings.radius,
      settings.horizontal,
      settings.vertical,
      if settings.is_enabled { (count + 1) as f32 } else { 0.0 },
    );
    (self.previous_benders, self.previous_bending) =
      before.map_or((self.benders, self.bending), |before| (before.benders, before.bending));
    self
  }
}
