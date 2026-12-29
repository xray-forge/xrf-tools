mod grass_view_cards;
mod grass_view_passes;

use xrf_math::glam::{IVec2, IVec4, Vec3};
use xrf_renderer_contract::{
  RenderAppliedGrass, RenderAppliedReport, RenderDrawableKind, RenderDrawableReport, RenderGrassSettings,
};

use crate::feature::scene::grass::build::grass_build::GrassBuild;
use crate::feature::scene::grass::build::grass_build_size::GrassBuildSize;
use crate::feature::scene::grass::build::grass_ring::GrassRing;
use crate::feature::scene::grass::cards::grass_card_build::GrassCardBuild;
use crate::feature::scene::grass::cards::grass_card_capacity::GrassCardCapacity;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::feature::scene::grass::grass_uniform::GrassUniform;
use crate::feature::scene::grass::grass_view_frame::GrassViewFrame;
use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::slots::grass_slot_light_uniform::GrassSlotLightUniform;
use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;
use crate::feature::scene::grass::wind::grass_wind::GrassWind;
use crate::feature::scene::grass::wind::grass_wind_uniform::GrassWindUniform;
use crate::feature::scene::wind::foliage_motion::FoliageMotion;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::frame::readback::stats_readback::StatsReadback;

/// Most slots planted in a frame, `dm_max_decompress`. The engine plants seven on the CPU; a camera step stales one row
/// of the ring, well within this.
const PLANT_BUDGET: u32 = 2048;

/// Most slots planted in a frame under an orthographic lens, where a level map's tile plants tens of thousands within
/// the frames it settles for.
const FLAT_PLANT_BUDGET: u32 = 32768;

/// View's planting of a level's grass, in a ring around its camera that caches planted slots, drawn into the G-buffer
/// swaying in the view's wind.
///
/// The ring and lists are remade when the settings outgrow them or need less than half. A changed density plants every
/// slot again.
pub(crate) struct GrassView {
  build: Option<GrassBuild>,
  values: GrassUniform,
  wind: GrassWind,
  /// Sway of this frame.
  sway: GrassWindUniform,
  /// Bend of the last frame, for the motion of bent tufts.
  bent: Option<GrassWindUniform>,
  /// This frame's puddle sites and their placement, where no tuft is planted.
  puddles: Option<(wgpu::TextureView, GrassPuddlesUniform)>,
  /// Grass level, steps, jitter and slope limit last planted with. A change of any plants every slot again.
  planted: Option<(u64, i32, u32, u32)>,
  /// Whether this frame plants and draws.
  is_drawn: bool,
  /// Cards for the grass's shadows and for the water's every-pixel reflected rays.
  cards: Option<GrassCards>,
  /// Whether the view traces the cards, and their instance mask (`GrassCards::SHADOW_MASK`,
  /// `GrassCards::REFLECTION_MASK`).
  is_card_traced: bool,
  card_mask: u8,
  /// Whether this frame lays the cards out anew or refits them.
  card_build: GrassCardBuild,
  /// Triangle capacity of the cards.
  card_capacity: GrassCardCapacity,
  /// Reach in metres to which the sun cascades draw the cards this frame, `None` where they draw none; traced cards may
  /// reach further.
  card_cascade_reach: Option<f32>,
  /// Planting as a traced hit reads it, with no models while none is drawn.
  trace: TraceGrassUniform,
  /// Readback of the cull's total.
  stats: StatsReadback,
  /// Readback of the triangles the cards asked for, a frame or more late, which sizes them.
  card_demand: StatsReadback,
  /// Uniform of the slots' light view, `None` while it is not shown.
  slot_light: Option<GrassSlotLightUniform>,
  /// Whether the camera cut since the last planting, which plants the whole ring at once, and whether this frame does
  /// so, which is owed again if the frame is abandoned.
  is_cut: bool,
  is_planting_cut: bool,
}

impl GrassView {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      build: None,
      values: GrassUniform {
        generation: 0,
        ..Default::default()
      },
      wind: GrassWind::default(),
      sway: GrassWindUniform::default(),
      bent: None,
      puddles: None,
      planted: None,
      is_drawn: false,
      cards: None,
      is_card_traced: false,
      card_mask: 0,
      card_build: GrassCardBuild::default(),
      card_capacity: GrassCardCapacity::default(),
      card_cascade_reach: None,
      trace: TraceGrassUniform::default(),
      stats: StatsReadback::new(device),
      card_demand: StatsReadback::new(device),
      slot_light: None,
      is_cut: false,
      is_planting_cut: false,
    }
  }

  /// Takes over the ring, the lists and the cards of `last`. Every slot is planted again and the cards laid out anew,
  /// since the generation goes on from the one that planted them.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.build = last.build;
    self.values.generation = last.values.generation;
    self.cards = last.cards;
    self.card_capacity = last.card_capacity;
  }

  /// Takes this frame's planting budget (`get_budget`) and clears the cut it answers.
  pub(crate) fn take_budget(&mut self, is_orthographic: bool) -> u32 {
    let budget: u32 = self.get_budget(is_orthographic);

    self.is_planting_cut = std::mem::take(&mut self.is_cut);

    budget
  }

  /// Returns the most stale slots the next frame plants. A jump fills over several frames, nearest first, but a cut
  /// plants every slot at once, so the new place is never shown without grass.
  pub(crate) fn get_budget(&self, is_orthographic: bool) -> u32 {
    if self.is_cut {
      u32::MAX
    } else if is_orthographic {
      FLAT_PLANT_BUDGET
    } else {
      PLANT_BUDGET
    }
  }

  /// Fits the planting to the settings and the camera, remaking the ring and lists when they no longer fit. It also
  /// fits the cards where the grass casts shadows, traced or drawn into the sun's cascades.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    level: Option<&GrassLevel>,
    settings: &RenderGrassSettings,
    frame: &GrassViewFrame<'_>,
  ) {
    let GrassViewFrame {
      camera,
      discard_below,
      time,
      is_windy,
      strength,
      foliage,
      puddles,
      slot_value,
      benders,
      ..
    } = *frame;

    // Shown even without the grass, since the slots exist either way.
    self.slot_light = slot_value.map(|value| GrassSlotLightUniform {
      grid: level.map_or(IVec4::ZERO, |level| IVec4::from_array(level.grid)),
      value: value as u32,
      _pad: [0; 3],
    });
    let wind: GrassWindUniform = self
      .wind
      .advance(time, FoliageMotion::of(is_windy), strength)
      .with_foliage(foliage)
      .with_alignment(settings.is_aligned)
      .with_bending((&settings.bending, camera.position, benders), self.bent.as_ref());

    self.bent = Some(wind);

    self.is_drawn = false;
    self.is_planting_cut = false;
    self.trace = TraceGrassUniform::default();

    // Disabled grass holds nothing; its ring and lists are remade and every slot planted once it is back.
    let Some(level) = level.filter(|level| settings.is_enabled && level.model_count > 0) else {
      self.release();

      return;
    };

    self.fit_cards(device, settings, frame);

    // `dm_current_size`, `dm_current_fade` and `d_size`, from `r__detail_radius` and `r__detail_density`.
    let reach: i32 = (settings.get_radius() / 4.0).floor() as i32 * 2;
    let density: f32 = Self::get_density(
      settings.density,
      reach,
      GrassRing::of(camera),
      device.limits().max_storage_buffer_binding_size,
    );
    let steps: i32 = (GrassRing::SLOT_METERS / density).ceil() as i32;
    let jitter: f32 = density / 1.7;
    let wanted: GrassBuildSize = GrassBuildSize::wanted(
      reach.cast_unsigned(),
      ((steps + 1) * (steps + 1)).cast_unsigned(),
      device.limits().max_storage_buffer_binding_size,
    );

    if self.build.as_ref().is_none_or(|build| !build.size.is_fitting(&wanted)) {
      self.build = Some(GrassBuild::new(device, wanted));
      // A new ring is empty, so every slot is planted.
      self.planted = None;
    }

    // A changed slope limit or a replaced level also plants every slot again.
    let slope_limit: f32 = settings.slope_limit.to_radians();
    let planted: (u64, i32, u32, u32) = (level.key, steps, jitter.to_bits(), slope_limit.to_bits());

    if self.planted != Some(planted) {
      self.planted = Some(planted);
      self.values.generation += 1;
    }

    let Some(build) = &self.build else {
      return;
    };
    let eye: Vec3 = Vec3::new(camera.position.x, camera.position.y, -camera.position.z);
    // Traced cards reach to their own radius, cards for the cascades alone only as far as those.
    let (card_reach, card_fade): (f32, f32) = GrassCards::get_reach(
      settings,
      if self.is_card_traced {
        None
      } else {
        self.card_cascade_reach
      },
    );

    self.values = GrassUniform {
      eye: eye.extend(if camera.is_orthographic() { 0.0 } else { 1.0 }),
      planes: camera.get_planes(),
      center: IVec2::new(
        (eye.x / GrassRing::SLOT_METERS + 0.5).floor() as i32,
        (eye.z / GrassRing::SLOT_METERS + 0.5).floor() as i32,
      ),
      reach,
      steps,
      grid: IVec4::from_array(level.grid),
      fade: 2.0 * reach as f32 - 0.5,
      jitter,
      height: settings.height,
      discard_below,
      per_cell: build.size.per_cell,
      bands: build.size.bands,
      capacity: build.size.capacity,
      model_count: level.model_count,
      tuft_reach: level.tuft_reach,
      slope_limit,
      card_reach,
      card_fade,
      card_slots: GrassCards::get_slots(card_reach).cast_signed(),
      card_thin_from: GrassCards::get_thin_from(self.is_card_traced),
      budget: self.take_budget(camera.is_orthographic()),
      ..self.values
    };
    self.lay_out_cards(device);
    self.sway = wind;
    self.puddles = Some((puddles.0.clone(), puddles.1));
    self.is_drawn = true;
    self.trace = TraceGrassUniform {
      grid: self.values.grid,
      steps,
      fade: self.values.fade,
      height: settings.height,
      model_count: level.model_count,
      slope_limit,
      card_reach: if self.get_trace_instance().is_some() {
        GrassCards::get_whole_reach(settings)
      } else {
        0.0
      },
      shadow_strength: settings.get_shadow_strength(),
      _pad: 0.0,
    };
  }

  /// Returns the spacing of the tufts: `density`, or wider for a flat `ring`, where the lists must hold every slot
  /// within `reach`. A view through a lens keeps its spacing and loses its farthest bands instead.
  pub(crate) fn get_density(density: f32, reach: i32, ring: GrassRing, binding_limit: u64) -> f32 {
    if ring == GrassRing::Lens {
      return density;
    }

    let line: u64 = u64::from(reach.unsigned_abs()) * 2 + 1;
    let room: u64 = binding_limit / GrassBuildSize::ITEM_BYTES / line.saturating_mul(line).max(1);
    // A slot has `steps + 1` candidates a side, so the most steps that fit are the root of the room less one.
    let steps: f32 = ((room as f32).sqrt().floor() - 1.0).max(1.0);

    density.max(GrassRing::SLOT_METERS / steps).min(0.99)
  }

  /// Returns the planting as a traced hit reads it this frame.
  pub(crate) fn get_trace_uniform(&self) -> &TraceGrassUniform {
    &self.trace
  }

  /// Returns the planting's generation, which changes whenever every slot is planted again.
  #[cfg(test)]
  pub(crate) fn get_generation(&self) -> u32 {
    self.values.generation
  }

  /// Returns the ring and lists, or `None` when the view holds none.
  #[cfg(test)]
  pub(crate) fn get_build(&self) -> Option<&GrassBuild> {
    self.build.as_ref()
  }

  /// Returns the cards, or `None` when the view keeps none.
  #[cfg(test)]
  pub(crate) fn get_cards(&self) -> Option<&GrassCards> {
    self.cards.as_ref()
  }

  /// Returns whether this frame laid its cards out anew instead of refitting them.
  #[cfg(test)]
  pub(crate) fn is_card_rebuilt(&self) -> bool {
    self.card_build.is_rebuilt()
  }

  /// Writes the grass as planted by `settings` into `applied`, or none where none is.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport, settings: &RenderGrassSettings) {
    applied.grass = self.get_applied(settings);
  }

  fn get_applied(&self, settings: &RenderGrassSettings) -> Option<RenderAppliedGrass> {
    let build = self.build.as_ref().filter(|_| self.is_drawn)?;
    let line: u32 = self.values.reach.cast_unsigned() * 2 + 1;
    let cells: u32 = line * line;
    let candidates: u32 = ((self.values.steps + 1) * (self.values.steps + 1)).cast_unsigned();

    Some(RenderAppliedGrass {
      radius: self.values.reach as f32 * GrassRing::SLOT_METERS,
      density: settings.density,
      height: settings.height,
      tufts: build.size.capacity.min(cells.saturating_mul(build.size.per_cell)),
      wanted: cells.saturating_mul(candidates),
    })
  }

  /// Returns the cull's latest total read back, a recent frame's, and the list capacity.
  pub(crate) fn take_report(&mut self) -> RenderDrawableReport {
    let [drawn, ..] = self.stats.take();

    RenderDrawableReport {
      kind: RenderDrawableKind::Grass,
      drawn,
      capacity: self
        .build
        .as_ref()
        .filter(|_| self.is_drawn)
        .map_or(0, |build| build.size.capacity),
    }
  }

  /// Releases everything the view holds; it is remade when needed.
  fn release(&mut self) {
    self.build = None;
    self.puddles = None;
    self.planted = None;
    self.cards = None;
  }
}

impl ViewFeature for GrassView {
  /// Requests the readbacks of the cull's total and the cards' demand.
  fn end_frame(&mut self) {
    self.stats.request();
    self.card_demand.request();
  }

  /// Drops the readbacks of the abandoned frame and remakes what it may have left unfinished.
  fn abandon_frame(&mut self) {
    self.stats.abandon();
    self.card_demand.abandon();
    // Whether the frame's card build and planting ran is unknown, so the cards are remade and laid out anew until every
    // slot is surely planted.
    self.cards = None;
    self.card_build = GrassCardBuild::default();
    // An abandoned cut frame planted nothing, so the next one plants the whole ring.
    self.is_cut |= std::mem::take(&mut self.is_planting_cut);
  }

  /// Restarts the grass's history. A motion restart resets the engine's sway, as at a view's first frame. A cut keeps
  /// the sway, which follows time and not the camera, and plants the whole ring next frame.
  ///
  /// Both forget last frame's benders, so a bent tuft has no motion from before the jump.
  fn restart(&mut self, restart: ViewRestart) {
    match restart {
      ViewRestart::Motion => self.wind = GrassWind::default(),
      ViewRestart::Cut => self.is_cut = true,
      ViewRestart::Light => {}
    }

    self.bent = None;
  }
}
