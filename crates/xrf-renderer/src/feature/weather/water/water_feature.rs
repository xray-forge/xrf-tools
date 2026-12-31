use xrf_renderer_contract::{RenderReflectionSettings, RenderViewOptions, RenderWaterMode, RenderWaterSettings};
use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::context::gpu_requirements::can_trace;
use crate::feature::effects::rain::rings::drop_rings::DropRings;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::sky::sky_views::SkyViews;
use crate::feature::weather::water::draw::traced_water::TracedWater;
use crate::feature::weather::water::draw::water_draw::WaterDraw;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::reflection::water_reflection_trace::WaterReflectionTrace;
use crate::feature::weather::water::refractive::refractive_water_frame::RefractiveWaterFrame;
use crate::feature::weather::water::refractive::refractive_water_scroll::RefractiveWaterScroll;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::feature::weather::water::refractive::water_flow::WaterFlow;
use crate::feature::weather::water::refractive::water_weather::WaterWeather;
use crate::feature::weather::water::water_frame::WaterFrame;
use crate::feature::weather::water::water_inputs::WaterInputs;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::frame::targets::screen_tiles::ScreenTiles;

/// Water of a view, kept between frames: its settings, this frame's uniforms, the scroll of the refractive water's
/// maps, and the reflection, which exists only while it is asked for.
#[derive(Default)]
pub(crate) struct WaterFeature {
  settings: RenderWaterSettings,
  /// Whether this frame draws water: it is on, some is in the frustum, and the view is not wireframe.
  is_drawn: bool,
  /// Whether the refractive water is on and the scene has water, in the frustum or not.
  has_refractive: bool,
  /// Screen tiles that the water in the frustum may touch, which bound the reflection's blur.
  tiles: ScreenTiles,
  uniform: WaterUniform,
  refractive: RefractiveWaterUniform,
  reflection: Option<WaterReflection>,
  /// Clocks of the refractive water's maps.
  flow: WaterFlow,
  /// Count of prepared frames, which picks the pixels that trace.
  frame: u32,
  /// Whether this frame traces the reflected ray of every water pixel.
  is_fully_traced: bool,
  /// Whether tracing every pixel is asked for. The water does so only while it is visible (`WaterVisibility`).
  is_full_trace_asked: bool,
}

impl WaterFeature {
  /// Adds the frame's water and returns the G-buffer's depth with the nearest water over it, or none when no water is
  /// drawn.
  ///
  /// `inputs` carries the rings of the refractive drops, the sun's visibility and the scene trace; rays the screen
  /// cannot resolve are traced only when the trace is built.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    WaterInputs {
      views,
      before_water,
      args,
      guides,
      rings,
      sun_seen,
      traced,
      nearest_depth,
    }: WaterInputs<'a>,
  ) -> Option<GraphTexture> {
    let traced: Option<TracedWater<'a>> = record.sky.zip(traced).map(|(sky, scene)| TracedWater { sky, scene });
    let views: &SkyViews = views.filter(|_| self.is_drawn())?;
    let passes: LevelPasses<'a> = record.passes;
    let draw: WaterDraw<'a> = WaterDraw {
      targets: record.handles,
      before_water: before_water.filter(|_| self.is_refractive()),
      view: record.view,
      textures: record.textures,
      layouts: record.statics.get_camera_draws().layouts,
      args,
      lit: record.lit,
      skies: [&views.cubes[0], &views.cubes[1]],
      sky_sampler: passes.sky.get_clamp(),
      water: self,
      nearest_depth,
      scene_trace: &passes.tracing.scene_trace,
      traced,
      rings,
      sun_seen,
      guides,
    };

    Some(passes.weather.water.add_passes(graph, bindings, runtime, draw))
  }

  /// Takes over the reflection of `last` with its history emptied, and the water counted as visible.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.reflection = last.reflection;
    self.restart(ViewRestart::Cut);
  }

  /// Prepares this frame's water: creates or drops the reflection's histories and computes the uniforms.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, options: &RenderViewOptions, frame: WaterFrame<'_>) {
    let settings: RenderWaterSettings = options.features.water;
    let was_drawn: bool = self.is_drawn;

    self.settings = settings;
    self.is_drawn = settings.is_enabled && !frame.tiles.is_empty() && !options.mode.is_wireframe;
    self.has_refractive = settings.is_enabled
      && frame.has_water
      && settings.mode == RenderWaterMode::Refractive
      && !options.mode.is_wireframe;
    self.tiles = frame.tiles;
    // The waves' motion is measured from the last frame, and is zero on a first frame.
    self.uniform = WaterUniform::new(&settings, frame.intensity, frame.time.now).following(frame.time.get_previous());
    // Also advanced for the engine's water, so switching back does not make the maps jump.
    self.flow.advance(
      frame.time,
      &settings.refractive,
      WaterWeather {
        wind: frame.wind,
        rain: frame.rain,
      },
    );
    self.is_fully_traced = false;
    self.is_full_trace_asked = false;

    // The reflection is kept while no water of the scene is in the frustum, so water that returns creates no new
    // histories. `end_frame` invalidates the history of a frame without water.
    if !self.has_refractive {
      self.reflection = None;

      return;
    }

    let reflections: RenderReflectionSettings = options.features.reflections;

    match frame.targets {
      Some(targets) if settings.refractive.reflectivity > 0.0 && reflections.is_water_reflected => {
        if self
          .reflection
          .as_ref()
          .is_none_or(|reflection| reflection.size != (targets.width, targets.height))
        {
          self.reflection = Some(WaterReflection::new(device, targets));
        }
      }
      _ => self.reflection = None,
    }

    let is_traced: bool = reflections.is_traced && can_trace(device);
    let is_full_trace_asked: bool = is_traced && reflections.is_water_fully_traced;
    // Water that enters the frustum counts as visible at once, as its readback arrives a frame or more late.
    let is_entering: bool = self.is_drawn && !was_drawn;
    let is_seen: bool = self.reflection.as_mut().is_some_and(|reflection| {
      reflection.visibility.take_readback();

      if is_entering {
        reflection.visibility.see();
      }

      reflection.visibility.is_visible()
    });
    // With a full trace every pixel traces every frame, without the dim wait. While no water is visible the rays go
    // through the list instead, as without a full trace.
    let is_fully_traced: bool = is_full_trace_asked && is_seen;

    self.frame = self.frame.wrapping_add(1);
    self.is_fully_traced = is_fully_traced && self.is_drawn && self.reflection.is_some();
    self.is_full_trace_asked = is_full_trace_asked && self.reflection.is_some();

    if let Some(reflection) = &mut self.reflection {
      reflection.fit_trace(device, is_traced, is_full_trace_asked);
    }

    self.refractive = RefractiveWaterUniform::new(
      &settings.refractive,
      RefractiveWaterFrame {
        wind: frame.wind,
        rain: frame.rain,
        scroll: RefractiveWaterScroll::new(&self.flow),
        is_reflected: self.reflection.is_some(),
        has_history: self
          .reflection
          .as_ref()
          .is_some_and(|reflection| reflection.histories.is_valid()),
        trace: WaterReflectionTrace {
          distance: if is_traced { reflections.distance } else { 0.0 },
          turns: if is_fully_traced { 1 } else { reflections.trace_interval },
          frame: self.frame,
          dim_turns: if reflections.is_ray_budgeted && !is_fully_traced {
            WaterReflection::DIM_TURNS
          } else {
            1
          },
          march_steps: reflections.water_steps,
          is_full: is_fully_traced,
        },
      },
    );
  }

  pub(crate) fn is_drawn(&self) -> bool {
    self.is_drawn
  }

  /// Returns whether this frame traces the reflected ray of every water pixel, which can hit the grass cards.
  pub(crate) fn is_fully_traced(&self) -> bool {
    self.is_fully_traced
  }

  /// Returns whether tracing every pixel is asked for; the water does so only while it is visible (`is_fully_traced`).
  pub(crate) fn is_full_trace_asked(&self) -> bool {
    self.is_full_trace_asked
  }

  /// Returns whether the refractive water is drawn, which refracts the scene before it.
  pub(crate) fn is_refractive(&self) -> bool {
    self.is_drawn && self.settings.mode == RenderWaterMode::Refractive
  }

  /// Returns whether the water is drawn in its flat colour.
  pub(crate) fn is_flat_colored(&self) -> bool {
    self.is_drawn && self.settings.mode == RenderWaterMode::FlatColor
  }

  /// Returns whether the scene has refractive water, in the frustum or not. What it reads is kept by this, so water
  /// that returns to the frustum creates nothing anew.
  pub(crate) fn has_refractive(&self) -> bool {
    self.has_refractive
  }

  /// Returns whether the refractive water is drawn with its reflection, which walks the frame's nearest depth.
  pub(crate) fn is_reflecting(&self) -> bool {
    self.is_refractive() && self.reflection.is_some()
  }

  /// Returns the screen tiles that the water in the frustum may touch.
  pub(crate) fn get_tiles(&self) -> &ScreenTiles {
    &self.tiles
  }

  pub(crate) fn get_uniform(&self) -> &WaterUniform {
    &self.uniform
  }

  /// Takes this frame's rings of the refractive drops.
  pub(crate) fn follow_rings(&mut self, rings: DropRings) {
    self.refractive.rings_tile = rings.tile;
    self.refractive.rings_reach = rings.reach;
    self.refractive.rings_strength = rings.strength;
    self.refractive.rings_aim = rings.aim;
  }

  /// Takes the reach of the grass cards (`TraceGrassUniform::card_reach`), which are prepared after the water.
  ///
  /// While every pixel traces, plants within `card_reach` are left to the trace, and the screen resolves those beyond
  /// it.
  pub(crate) fn follow_grass_cards(&mut self, card_reach: f32) {
    self.refractive.plant_reach = if self.is_fully_traced { card_reach } else { 0.0 };
  }

  pub(crate) fn get_refractive_uniform(&self) -> &RefractiveWaterUniform {
    &self.refractive
  }

  /// Returns the reflection of the refractive water, while it reflects.
  pub(crate) fn get_reflection(&self) -> Option<&WaterReflection> {
    self.reflection.as_ref()
  }
}

impl ViewFeature for WaterFeature {
  /// Requests the visibility that this frame copied, and swaps the reflection's histories, or invalidates them when no
  /// water was drawn.
  fn end_frame(&mut self) {
    let Some(reflection) = self.reflection.as_mut() else {
      return;
    };

    reflection.visibility.request();

    if self.is_drawn {
      reflection.histories.swap();
    } else {
      reflection.histories.invalidate();
    }
  }

  /// Drops the visibility copied by an unsubmitted frame.
  fn abandon_frame(&mut self) {
    if let Some(reflection) = &self.reflection {
      reflection.visibility.abandon();
    }
  }

  /// Resets the water's state by the kind of restart.
  ///
  /// A motion restart resets the maps' clocks, the traced pixels' turn and the reflection. A cut invalidates the
  /// reflection's history and counts the water as visible. A lighting cut only invalidates the history.
  fn restart(&mut self, restart: ViewRestart) {
    match restart {
      ViewRestart::Motion => {
        self.flow = WaterFlow::default();
        self.frame = 0;
        self.reflection = None;
      }
      ViewRestart::Cut => {
        if let Some(reflection) = &mut self.reflection {
          reflection.histories.invalidate();
          reflection.visibility.see();
        }
      }
      ViewRestart::Light => {
        if let Some(reflection) = &mut self.reflection {
          reflection.histories.invalidate();
        }
      }
    }
  }
}
