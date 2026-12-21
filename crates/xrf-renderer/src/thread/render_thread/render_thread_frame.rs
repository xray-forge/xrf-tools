use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet};
use xrf_reflex::ReflexMarker;
use xrf_renderer_contract::{
  RenderAssetSource, RenderFrameRate, RenderLoadReport, RenderMemoryReport, RenderSceneFeedback, RenderSceneFrame,
  RenderSceneId, RenderViewFrame, RenderViewInput, RenderViewSequenceCapture, RenderViewportId, RenderWorld,
};
use xrf_renderer_core::{GraphOwner, GraphPassTime, GraphTaggedTime};
use xrf_streaming::LoadWorkers;

use super::{POOL_SWEEP, RenderThread};
use crate::context::gpu_memory_budget::GpuMemoryBudget;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::frame_upload::FrameUpload;
use crate::frame::readback::gpu_memory::GpuMemory;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::streaming_pool::StreamingPool;
use crate::scene::streaming_pool_candidate::StreamingPoolCandidate;
use crate::scene::texture::sky_texture_requests::SkyTextureRequests;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::view::scene_view::SceneView;
use crate::view::view_settle::ViewSettle;
use crate::viewport::render_viewport::RenderViewport;
use crate::viewport::reported_graph::ReportedGraph;
use crate::viewport::reported_reflex::ReportedReflex;

impl RenderThread {
  /// Runs one frame and returns whether windows were presented. Nothing presents without a GPU, window or graph; while
  /// passes build, only window UI overlays draw. Scenes take world posts even when nothing draws, so no post is lost.
  pub(super) fn frame(&mut self) -> bool {
    xrf_profiler::scope!("frame");

    let pacing: FramePacing = self.get_pacing();

    let interval: Option<Duration> = self.get_frame_rate().get_interval();

    self.drive_reflex(pacing);
    self.latency_frame += 1;

    // A limit's start, NVIDIA Reflex's sleep and the swapchain's wait all come before the frame's clock is read where a
    // window is low latency, so the cameras it draws are read once all let it start.
    self.pacer.set_pacing(pacing);
    self.pacer.wait_for_start(interval);
    self.sleep_reflex();

    let started: Instant = Instant::now();

    self.acquire_low_latency_windows();

    let now: Instant = Instant::now();
    let delta: Duration = now.duration_since(self.last_frame);

    self.mark_reflex(ReflexMarker::InputSample);
    self.last_frame = now;
    self.pacer.begin(started, interval);

    let (clock, clock_delta): (Instant, Duration) = self.tick_clock(now);
    let scene_frames: HashMap<RenderSceneId, RenderSceneFrame> = self.advance_world(clock, clock_delta);

    self.mark_reflex(ReflexMarker::SimulationEnd);

    // A shader written while the passes are built is read once they are, so none is built from a library older than
    // the one the rest are refreshed from.
    if self.starting.is_none() {
      let mut changed: Vec<&'static str> = self
        .shader_overrides
        .take()
        .map(|modules| self.shaders.set_overrides(modules))
        .unwrap_or_default();

      if self.shader_watcher.take_changed() {
        changed.extend(self.shaders.reload());
      }

      if !changed.is_empty()
        && let Some(RunningGpu { gpu, surfaces, .. }) = &mut self.running
      {
        gpu.refresh(&self.shaders, &changed);
        surfaces.refresh(gpu.get_pipeline_source(&self.shaders));
      }
    }

    if self.starting.is_some() {
      return self.draw_starting();
    }

    self.mark_reflex(ReflexMarker::RenderSubmitStart);

    let Some((mut encoder, span)) = self.begin_frame_work(delta, now) else {
      return false;
    };
    let live: HashSet<RenderSceneId> = self.ingest_scenes(scene_frames, &mut encoder);

    self.show_asked_scenes();
    self.retain_scenes(&live);
    self.prefetch_skipped_view_textures();
    self.keep_textures(now, &mut encoder);

    let is_presented: bool = self.draw_windows(now.elapsed(), span, encoder);

    if let Some(running) = &self.running {
      running.gpu.context.dlss.release_dropped();
    }

    self.report_viewports(now);
    self.save_level_pipelines();

    is_presented
  }

  /// The time the frame begun at `wall` is drawn at, and how far that is from the last frame's: the time a sequence
  /// draws its scene at while one draws, else the frames' own clock's. Every scene moves to it.
  fn tick_clock(&mut self, wall: Instant) -> (Instant, Duration) {
    let own: Instant = self.clock.tick(wall);
    let paced: Option<Instant> = self.viewports.values().find_map(|viewport| {
      let time: Duration = viewport.get_sequence()?.get_time()?;
      let scene: &LevelScene = self.scenes.get(&viewport.get_shown_scene()?)?;

      scene.get_instant(time)
    });
    let now: Instant = paced.unwrap_or(own);
    let delta: Duration = now.saturating_duration_since(self.drawn_at);

    self.drawn_at = now;

    for scene in self.scenes.values_mut() {
      scene.set_now(now);
    }

    (now, delta)
  }

  /// Keeps the driver's pipelines once a level first stands drawn on this GPU, by when its passes made most of theirs.
  fn save_level_pipelines(&mut self) {
    let Some(running) = &mut self.running else {
      return;
    };

    if running.is_level_cache_saved || !self.scenes.values().any(|scene| scene.is_ready(&running.gpu.textures)) {
      return;
    }

    running.gpu.save_driver_cache(self.derived_data.as_deref());
    running.is_level_cache_saved = true;
  }

  /// Runs the world inline before the frame: it moves each viewport's camera and weather, then streams each scene and
  /// plays what lives in it, and answers what each scene takes in. Without a GPU no scene could take in what the world
  /// posts, so the scenes wait for one rather than stream into nothing.
  fn advance_world(&mut self, now: Instant, delta: Duration) -> HashMap<RenderSceneId, RenderSceneFrame> {
    xrf_profiler::scope!("advance world");

    let mut world: MutexGuard<'_, dyn RenderWorld> = self.world.lock().unwrap_or_else(PoisonError::into_inner);

    for viewport in self.viewports.values_mut() {
      let mut skies: SkyTextureRequests<'_> = SkyTextureRequests {
        cache: self.running.as_mut().map(|running| &mut running.gpu.weather_textures),
        source: viewport
          .get_world()
          .scene
          .and_then(|scene| self.scenes.get(&scene))
          .map(|scene| Arc::clone(&scene.source) as Arc<dyn RenderAssetSource>),
        is_clouded: viewport.get_options().show.is_clouded,
      };
      let sequence: Option<RenderViewSequenceCapture> = viewport
        .get_sequence()
        .filter(|sequence| sequence.get_time().is_some())
        .map(|sequence| {
          if sequence.is_starting() {
            RenderViewSequenceCapture::Starting
          } else {
            RenderViewSequenceCapture::Drawing
          }
        });
      let frame: RenderViewFrame = world.advance_view(
        viewport.get_id(),
        RenderViewInput {
          now,
          delta,
          height: viewport.get_css_height(),
          options: viewport.get_options(),
          skies: &mut skies,
          sequence,
        },
      );

      viewport.follow_world(frame);
    }

    if self.running.is_none() {
      return HashMap::new();
    }

    let mut feedback: HashMap<RenderSceneId, RenderSceneFeedback> = self
      .scenes
      .iter_mut()
      .map(|(id, scene)| (*id, scene.take_feedback()))
      .collect();

    Self::mark_skeletons(&mut feedback, self.viewports.values());

    for scene in self.evicted_scenes.drain() {
      feedback.entry(scene).or_default().is_evicted = true;
    }

    world.advance_scenes(now, feedback)
  }

  /// Tells in `feedback` the scenes any of `viewports` draws the skeletons of, one the world opened on this frame and no
  /// scene stands for yet included, so its first frame draws them.
  pub(crate) fn mark_skeletons<'v>(
    feedback: &mut HashMap<RenderSceneId, RenderSceneFeedback>,
    viewports: impl IntoIterator<Item = &'v RenderViewport>,
  ) {
    for scene in viewports.into_iter().flat_map(RenderViewport::list_skeleton_scenes) {
      feedback.entry(scene).or_default().is_skeleton_drawn = true;
    }
  }

  /// Opens the frame's encoder, which read its cameras at `now`, and grants its time-sliced work and streaming against
  /// one budget, the streaming's rounds first, from the timers read back since, a load's own while any scene loads as
  /// the last frame left it; answers the encoder and the latest frame's span read back. None without a GPU.
  fn begin_frame_work(&mut self, delta: Duration, now: Instant) -> Option<(FrameEncoder, Option<FrameSpan>)> {
    let frame_rate: RenderFrameRate = self.get_frame_rate();
    let is_loading: bool = self.scenes.values().any(LevelScene::is_loading);
    let running: &mut RunningGpu = self.running.as_mut()?;
    let mut encoder: FrameEncoder = running.begin_encoder();
    let times: Vec<GraphTaggedTime> = running.runtime.timer.take_tagged();
    let spans: Vec<FrameSpan> = running.frame_span.take(&running.gpu.context.queue);
    let span: Option<FrameSpan> = spans.last().copied();
    let budget: f32 = self.time_slice_budget.update(
      delta,
      span.map(|span| span.gpu),
      frame_rate,
      self.settings.time_slice_budget,
      is_loading,
    );

    self.time_slicer.begin(budget, &times, &spans);
    running
      .frame_span
      .begin(&mut encoder, self.time_slicer.get_frame(), now);

    Some((encoder, span))
  }

  /// Feeds each scene what the world posted, making new ones (`RenderSceneFrame::opened`); returns the scenes the world
  /// still holds.
  ///
  /// A scene keeps its acceleration structures while a viewport traces it (`RenderViewOptions::is_scene_traced`); one
  /// kept loaded with no viewport keeps them while any viewport traces, so it stands built once shown, and one released
  /// lets them go with the rest of what a level shown again reads afresh.
  fn ingest_scenes(
    &mut self,
    mut scene_frames: HashMap<RenderSceneId, RenderSceneFrame>,
    encoder: &mut FrameEncoder,
  ) -> HashSet<RenderSceneId> {
    let live: HashSet<RenderSceneId> = scene_frames.keys().copied().collect();
    let shown: HashSet<RenderSceneId> = self
      .viewports
      .values()
      .filter_map(|viewport| viewport.get_world().scene)
      .collect();
    let traced: HashSet<RenderSceneId> = self
      .viewports
      .values()
      .filter(|viewport| viewport.get_options().is_scene_traced())
      .filter_map(|viewport| viewport.get_world().scene)
      .collect();
    let Some(RunningGpu { gpu, .. }) = &mut self.running else {
      return live;
    };

    for (id, frame) in scene_frames.drain() {
      let is_kept: bool = !frame.is_released && !shown.contains(&id);
      let scene: &mut LevelScene = self.scenes.entry(id).or_insert_with(|| {
        LevelScene::new(
          &gpu.context.device,
          &gpu.context.queue,
          &gpu.view_layout,
          Arc::clone(&frame.source),
          frame.workers.clone(),
          frame.opened,
        )
      });
      let workers: LoadWorkers = frame.workers.clone();

      // What the scene asks for as it takes its frame in loads at its level's priority.
      gpu.textures.ask_as(&workers, |textures| {
        scene.advance(
          FrameUpload {
            device: &gpu.context.device,
            queue: &gpu.context.queue,
            encoder: &mut *encoder,
          },
          textures,
          &mut gpu.weather_textures,
          &mut self.time_slicer,
          frame,
        );
      });

      // Made when a view starts tracing, let go when none does.
      if traced.contains(&id) || (is_kept && !traced.is_empty()) {
        scene.update_trace(
          FrameUpload {
            device: &gpu.context.device,
            queue: &gpu.context.queue,
            encoder: &mut *encoder,
          },
          &mut self.time_slicer,
        );
      } else {
        scene.drop_trace();
      }
    }

    live
  }

  /// Shows each viewport the scene it asks for: a level at once, unless it is made again after a restart; a scene of
  /// models alone, or a level made again, once it can be drawn whole, the one before drawn until then, so a model
  /// swapped never leaves the viewport empty.
  fn show_asked_scenes(&mut self) {
    let Some(RunningGpu { gpu, surfaces, .. }) = &self.running else {
      return;
    };

    for viewport in self.viewports.values_mut() {
      let asked: Option<RenderSceneId> = viewport.get_world().scene;
      let shown: Option<RenderSceneId> = viewport.get_shown_scene();

      // One still waiting for a scene asked for no more would wait for ever.
      if viewport
        .get_capture()
        .is_some_and(|capture| ![asked, shown].contains(&Some(capture.get_scene())))
      {
        viewport.stop_capture("The viewport no longer asks for the scene the capture was asked of");
      }

      if asked == shown {
        continue;
      }

      let Some(asked) = asked else {
        viewport.hide();

        continue;
      };
      let Some(scene) = self.scenes.get(&asked) else {
        continue;
      };
      let is_held: bool = self.reopening.is_held(asked);
      let is_shown: bool = match is_held {
        true => self.reopening.release(asked, scene, &gpu.textures),
        false => shown.is_none() || scene.source.get_sector_count() > 0 || scene.is_ready(&gpu.textures),
      };

      // A swapchain made right after another backend's let go of the window can present without the window showing it
      // until it is configured again; the restarted level is the frame that does.
      if is_held
        && is_shown
        && let Some(window) = surfaces.swapchains.get(&viewport.get_window())
      {
        window.configure_again();
      }

      if is_shown {
        viewport.show(
          asked,
          SceneView::new(&gpu.context.device, &gpu.context.queue, &gpu.view_layout),
        );
      }
    }
  }

  /// Lets a scene the world let go (`live` holds the ones it keeps) go once no viewport shows it.
  pub(super) fn retain_scenes(&mut self, live: &HashSet<RenderSceneId>) {
    let shown: HashSet<RenderSceneId> = self
      .viewports
      .values()
      .filter_map(RenderViewport::get_shown_scene)
      .collect();

    self.scenes.retain(|id, _| live.contains(id) || shown.contains(id));
    self.reopening.retain(live);
  }

  /// Keeps the textures: the streaming pools swept every `POOL_SWEEP`, then the copies of those the loaders staged
  /// recorded and the textures bound, the sequences' frames due at the frame's time shown, and the weather's textures
  /// brought up.
  fn keep_textures(&mut self, now: Instant, encoder: &mut FrameEncoder) {
    self.sweep_pools(now);

    let held_time: Option<Duration> = self.viewports.values().find_map(RenderViewport::get_held_time);
    let Some(RunningGpu { gpu, .. }) = &mut self.running else {
      return;
    };
    xrf_profiler::scope!("texture binds");

    gpu.textures.update(&gpu.context.device, encoder);
    // todo: play the sequences by each scene's level clock, so a host's pause holds them as it holds the rest.
    // Every scene shares them, so a capture holding its time holds them all for its few frames.
    let played_at: Instant = held_time
      .and_then(|time| gpu.textures.get_sequences_start().checked_add(time))
      .unwrap_or(self.drawn_at);

    gpu.textures.play(encoder, played_at);
    gpu.weather_textures.update(&gpu.context.device, &gpu.context.queue);
  }

  /// Keeps the streaming pools, at most every `POOL_SWEEP`, sized by the settings or from the driver's budget: lets go
  /// of the oldest released scenes while their sectors pass the geometry pool or the textures the texture pool, telling
  /// the world with the next frame's feedback, then of the oldest textures no scene samples while the textures pass
  /// theirs. Where the driver says the process holds more than its budget, every released scene and texture goes, and
  /// every transient texture idle in the graph's pool.
  pub(super) fn sweep_pools(&mut self, now: Instant) {
    let Some(RunningGpu { gpu, runtime, .. }) = &mut self.running else {
      return;
    };

    if now.duration_since(self.pools_swept) < POOL_SWEEP {
      return;
    }

    xrf_profiler::scope!("streaming pool sweep");

    self.pools_swept = now;

    let memory: Option<GpuMemoryBudget> = GpuMemoryBudget::read(&gpu.context.adapter);
    let budget: Option<u64> = memory.as_ref().map(|memory| memory.budget);
    let is_short: bool = memory.is_some_and(|memory| memory.used > memory.budget);

    if is_short {
      runtime.pool.trim_idle(0);
    }

    self
      .texture_pool
      .resize(self.settings.streaming_pools.get_texture_bytes(budget));
    self
      .geometry_pool
      .resize(self.settings.streaming_pools.get_geometry_bytes(budget));

    // How many scenes sample each slot, so a released scene's textures count only where it alone samples them.
    let mut samplers: HashMap<u32, u32> = HashMap::new();
    let scene_slots: Vec<(RenderSceneId, HashSet<u32>)> = self
      .scenes
      .iter()
      .map(|(id, scene)| (*id, scene.list_texture_slots().collect()))
      .collect();

    for slot in scene_slots.iter().flat_map(|(_, slots)| slots) {
      *samplers.entry(*slot).or_default() += 1;
    }

    let released: Vec<StreamingPoolCandidate<RenderSceneId, Instant, 2>> = scene_slots
      .iter()
      .filter_map(|(id, slots)| {
        let scene: &LevelScene = &self.scenes[id];
        let released: Instant = scene.get_released()?;
        let own: u64 = gpu
          .textures
          .count_bytes(slots.iter().filter(|slot| samplers[*slot] == 1));

        Some(StreamingPoolCandidate {
          key: *id,
          released,
          bytes: [scene.get_sector_bytes(), own],
        })
      })
      .collect();

    self
      .geometry_pool
      .hold(self.scenes.values().map(LevelScene::get_sector_bytes).sum());
    self.texture_pool.hold(gpu.textures.count_held());
    let held: HashMap<RenderSceneId, [u64; 2]> = released
      .iter()
      .map(|candidate| (candidate.key, candidate.bytes))
      .collect();

    self.evicted_scenes = StreamingPool::evict(released, [&mut self.geometry_pool, &mut self.texture_pool], is_short)
      .into_iter()
      .collect();

    for scene in &self.evicted_scenes {
      let [sectors, textures]: [u64; 2] = held[scene];

      log::info!(
        "Streaming pools let go of released scene {}, {:.0} MiB of sectors and {:.0} MiB of textures{}",
        scene.0,
        sectors as f64 / 1_048_576.0,
        textures as f64 / 1_048_576.0,
        if is_short {
          ", as the driver reports memory short"
        } else {
          ""
        }
      );
    }
    self.geometry_pool.warn_overrun();

    // A scene let go still samples its textures until the world drops it, so they are released by a later sweep.
    let sampled: HashSet<u32> = samplers.into_keys().collect();
    let environments: HashSet<u32> = self
      .scenes
      .values()
      .flat_map(LevelScene::list_environment_slots)
      .collect();

    gpu.textures.retain(&sampled, &mut self.texture_pool, is_short);
    gpu.textures.get_environments_mut().retain(&environments);

    // Until the scenes let go are dropped, the textures they alone sample would read as in use.
    if self.evicted_scenes.is_empty() {
      self.texture_pool.warn_overrun();
    }
  }

  /// Delivers what earlier frames' reads asked for, without waiting on this frame's work, and reports each viewport:
  /// its readbacks answered, its frame with the GPU memory's totals and the graph, and its scene's load.
  fn report_viewports(&mut self, now: Instant) {
    let hidden: HashSet<RenderViewportId> = self
      .viewports
      .iter()
      .filter(|(_, viewport)| !self.is_drawn(viewport))
      .map(|(id, _)| *id)
      .collect();
    let Some(RunningGpu {
      gpu, runtime, reflex, ..
    }) = &mut self.running
    else {
      return;
    };
    let _ = gpu.context.device.poll(wgpu::PollType::Poll);

    // The windows' own passes belong to every viewport, so they go to each viewport reporting, not only the first.
    let is_any_due: bool = self.viewports.values().any(|viewport| viewport.is_report_due(now));
    let memory: Option<RenderMemoryReport> = is_any_due.then(|| {
      Self::report_memory(
        &mut self.peak_allocated,
        &GpuMemory::count(&gpu.context.adapter, &gpu.context.device),
        [&self.texture_pool, &self.geometry_pool],
      )
    });

    xrf_profiler::scope!("frame report");

    let composition: Vec<GraphPassTime> = if is_any_due {
      runtime.timer.take(GraphOwner::Frame)
    } else {
      Vec::new()
    };
    // The driver's report holds 64 frames, so it is read only in a round a report is due.
    let reported: Option<ReportedReflex> = is_any_due.then(|| ReportedReflex {
      is_pacing: reflex.is_pacing(),
      latency: reflex.read_latency().map(|report| report.game_to_render_latency),
    });

    for (viewport_id, viewport) in &mut self.viewports {
      if let Some(reported) = reported {
        viewport.note_reflex(reported);
      }

      viewport.answer_readbacks(&self.scenes);
      viewport.report(
        now,
        memory.as_ref(),
        &mut self.scenes,
        ReportedGraph {
          timer: &mut runtime.timer,
          composition: &composition,
          graph: self.graph_report.as_ref().map(|(_, report)| report),
          late_pipelines: gpu.pipelines.get_late_count() as u32,
        },
      );

      if let Some(id) = viewport.get_shown_scene()
        && let Some(scene) = self.scenes.get(&id)
      {
        let load: RenderLoadReport = scene.describe_load(id, &gpu.textures);
        // A view not made yet, its window hidden since the scene showed, has drawn no cut.
        let settle: ViewSettle = viewport
          .get_shown_view()
          .map_or_else(ViewSettle::default, SceneView::get_settle);

        viewport.get_page_mut().tell_load(load);
        viewport
          .get_page_mut()
          .tell_settle(settle, &load, hidden.contains(viewport_id));
      }
    }
  }

  /// The report of `memory`, `peak_allocated` carried on by what it holds allocated, with what the texture and geometry
  /// `pools` hold.
  pub(super) fn report_memory(
    peak_allocated: &mut Option<u64>,
    memory: &GpuMemory,
    [textures, geometry]: [&StreamingPool; 2],
  ) -> RenderMemoryReport {
    if let Some(allocated) = memory.allocated {
      *peak_allocated = Some(peak_allocated.map_or(allocated, |peak| peak.max(allocated)));
    }

    RenderMemoryReport {
      texture_pool: textures.report(),
      geometry_pool: geometry.report(),
      ..memory.report(*peak_allocated)
    }
  }
}
