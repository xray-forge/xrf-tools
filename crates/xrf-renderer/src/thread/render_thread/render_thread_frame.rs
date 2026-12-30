use std::sync::{Arc, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet};
use xrf_reflex::ReflexMarker;
use xrf_renderer_contract::{
  RenderAssetSource, RenderFrameRate, RenderLoadReport, RenderMemoryReport, RenderSceneFeedback, RenderSceneFrame,
  RenderSceneId, RenderViewFrame, RenderViewInput, RenderViewOptions, RenderViewSequenceCapture, RenderViewportId,
  RenderWorld,
};
use xrf_renderer_core::{FrameEncoder, GraphOwner, GraphPassTime, GraphTaggedTime};
use xrf_streaming::{LoadPriority, LoadWorkers};

use super::{POOL_SWEEP, RELEASED_SCENES_MOST, RenderThread};
use crate::context::gpu_memory_budget::GpuMemoryBudget;
use crate::frame::frame_upload::FrameUpload;
use crate::frame::readback::gpu_memory::GpuMemory;
use crate::frame::timing::pacing::frame_pacing::FramePacing;
use crate::frame::timing::span::frame_span::FrameSpan;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::streaming_pool::StreamingPool;
use crate::scene::streaming_pool_candidate::StreamingPoolCandidate;
use crate::scene::texture::sky_texture_requests::SkyTextureRequests;
use crate::scene::texture::texture_upload_pace::TextureUploadPace;
use crate::thread::gpu::persistent_pipeline_cache::PersistentPipelineCache;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::view::render_scene::RenderScene;
use crate::view::scene_view::SceneView;
use crate::view::view_settle::ViewSettle;
use crate::viewport::render_viewport::RenderViewport;
use crate::viewport::reported_graph::ReportedGraph;
use crate::viewport::reported_reflex::ReportedReflex;

impl RenderThread {
  /// Runs one frame and returns whether a window was presented.
  ///
  /// Nothing is presented without a GPU or a window, and only window UI overlays are drawn while passes build. Without
  /// a running GPU the scenes do not advance, so none of the world's posts are lost.
  pub(super) fn frame(&mut self) -> bool {
    xrf_profiler::scope!("frame");

    let pacing: FramePacing = self.get_pacing();

    let interval: Option<Duration> = self.get_frame_rate().get_interval();

    self.drive_reflex(pacing);
    self.latency_frame += 1;

    // In a low-latency window the rate limit, NVIDIA Reflex and the swapchain all wait before the frame's clock is
    // read, so the cameras are as recent as possible.
    self.pacer.set_pacing(pacing);
    self.pacer.wait_for_start(interval);
    self.wait_for_gpu(pacing);

    let started: Instant = Instant::now();

    self.acquire_low_latency_windows();

    let now: Instant = Instant::now();
    let delta: Duration = now.duration_since(self.last_frame);

    self.mark_reflex(ReflexMarker::InputSample);
    self.last_frame = now;
    self.pacer.begin(started, interval);
    self.pacer.note_image_wait(now.duration_since(started));

    let (clock, clock_delta): (Instant, Duration) = self.tick_clock(now);
    let scene_frames: HashMap<RenderSceneId, RenderSceneFrame> = self.advance_world(clock, clock_delta);

    self.mark_reflex(ReflexMarker::SimulationEnd);

    // Shaders written while passes build are read after the build, so all passes come from one version of the library.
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
        xrf_profiler::scope!("refresh shaders");

        gpu.refresh(&self.shaders, &changed);
        surfaces.refresh(gpu.get_pipeline_source(&self.shaders));
      }
    }

    if self.starting.is_some() {
      return self.draw_starting();
    }

    self.mark_reflex(ReflexMarker::RenderSubmitStart);

    let Some((mut encoder, spans)) = self.begin_frame_work(delta, now) else {
      return false;
    };
    let live: HashSet<RenderSceneId> = self.ingest_scenes(scene_frames, &mut encoder);

    self.show_asked_scenes(now);
    self.hold_idle_resources();
    self.retain_scenes(&live);
    self.prefetch_skipped_view_textures();
    self.keep_textures(now, &mut encoder);
    self.stream_textures();

    let is_presented: bool = self.draw_windows(now.elapsed(), &spans, encoder);

    if let Some(running) = &self.running {
      running.gpu.context.dlss.release_dropped();
    }

    self.report_viewports(now);
    self.save_level_pipelines();

    is_presented
  }

  /// Returns the draw time of the frame begun at `wall` and the time since the last frame, and sets it on every scene.
  ///
  /// A drawing sequence sets the time; otherwise it is the frames' own clock.
  fn tick_clock(&mut self, wall: Instant) -> (Instant, Duration) {
    let own: Instant = self.clock.tick(wall);
    let paced: Option<Instant> = self.viewports.values().find_map(|viewport| {
      let time: Duration = viewport.get_sequence()?.get_time()?;
      let scene: &RenderScene = self.scenes.get(&viewport.get_shown_scene()?)?;

      scene.level.get_instant(time)
    });
    let now: Instant = paced.unwrap_or(own);
    let delta: Duration = now.saturating_duration_since(self.drawn_at);

    self.drawn_at = now;

    for scene in self.scenes.values_mut() {
      scene.level.set_now(now);
    }

    (now, delta)
  }

  /// Saves the pipelines once a level is first ready on this GPU, when its passes have built most of theirs. A loader
  /// thread does it, since hashing and writing the data takes longer than a frame has to spare. While it waits its turn
  /// it holds no pipeline, so it never keeps the device of a GPU that is released.
  fn save_level_pipelines(&mut self) {
    let Some(running) = &mut self.running else {
      return;
    };

    if running.is_pipeline_save_started
      || !self
        .scenes
        .values()
        .any(|scene| scene.level.is_ready(&running.gpu.textures))
    {
      return;
    }

    let persistent_pipelines: Weak<PersistentPipelineCache> = Arc::downgrade(&running.gpu.persistent_pipelines);

    self.workers.submit(LoadPriority::Background, move || {
      if let Some(persistent_pipelines) = persistent_pipelines.upgrade() {
        persistent_pipelines.save();
      }
    });
    running.is_pipeline_save_started = true;
  }

  /// Advances the world before the frame: each viewport's camera and weather, then each scene's streaming and effects.
  ///
  /// Returns the updates for each scene. Without a GPU the scenes are not advanced, since none could take the world's
  /// posts.
  fn advance_world(&mut self, now: Instant, delta: Duration) -> HashMap<RenderSceneId, RenderSceneFrame> {
    xrf_profiler::scope!("advance world");

    let mut world: MutexGuard<'_, dyn RenderWorld> = {
      xrf_profiler::scope!("lock world");

      self.world.lock().unwrap_or_else(PoisonError::into_inner)
    };

    for viewport in self.viewports.values_mut() {
      let mut skies: SkyTextureRequests<'_> = SkyTextureRequests {
        cache: self.running.as_mut().map(|running| &mut running.gpu.weather_textures),
        source: viewport
          .get_world()
          .scene
          .and_then(|scene| self.scenes.get(&scene))
          .map(|scene| Arc::clone(&scene.level.source) as Arc<dyn RenderAssetSource>),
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
      .map(|(id, scene)| (*id, scene.level.take_feedback()))
      .collect();

    Self::mark_skeletons(&mut feedback, self.viewports.values());

    for scene in self.evicted_scenes.drain() {
      feedback.entry(scene).or_default().is_evicted = true;
    }

    world.advance_scenes(now, feedback)
  }

  /// Marks in `feedback` the scenes whose skeletons any of `viewports` draws.
  ///
  /// A scene the world has just opened, without a renderer scene yet, is included, so its first frame draws them.
  pub(crate) fn mark_skeletons<'v>(
    feedback: &mut HashMap<RenderSceneId, RenderSceneFeedback>,
    viewports: impl IntoIterator<Item = &'v RenderViewport>,
  ) {
    for scene in viewports.into_iter().flat_map(RenderViewport::list_skeleton_scenes) {
      feedback.entry(scene).or_default().is_skeleton_drawn = true;
    }
  }

  /// Opens the frame's encoder and starts its time slicing budget from the GPU times read back since the last frame.
  ///
  /// `now` is when the cameras were read. The budget is the loading one while any scene loads. Returns the encoder and
  /// the frame spans read back, oldest first, or `None` without a GPU.
  fn begin_frame_work(&mut self, delta: Duration, now: Instant) -> Option<(FrameEncoder, Vec<FrameSpan>)> {
    xrf_profiler::scope!("begin frame");

    let frame_rate: RenderFrameRate = self.get_frame_rate();
    let is_loading: bool = self.scenes.values().any(|scene| scene.level.is_loading());
    let running: &mut RunningGpu = self.running.as_mut()?;
    let mut encoder: FrameEncoder = running.begin_encoder();
    let times: Vec<GraphTaggedTime> = running.runtime.timer.take_tagged();
    let spans: Vec<FrameSpan> = running.frame_span.take(&running.gpu.context.queue);

    for span in &spans {
      let gpu: Duration = Duration::from_secs_f32(span.gpu / 1000.0);

      self.pacer.note_gpu_time(gpu);
      running.just_in_time.note_gpu_time(gpu);
    }

    let budget: f32 = self.time_slice_budget.update(
      delta,
      spans.last().map(|span| span.gpu),
      frame_rate,
      self.settings.time_slice_budget,
      is_loading,
    );

    self.time_slicer.begin(budget, &times, &spans);
    running
      .frame_span
      .begin(&mut encoder, self.time_slicer.get_frame(), now);

    Some((encoder, spans))
  }

  /// Passes each scene its updates from the world, creating new scenes, and returns the scenes the world still holds.
  ///
  /// A scene keeps its acceleration structures while a viewport traces it (`RenderViewOptions::is_scene_traced`). A
  /// scene kept loaded without a viewport keeps them while any viewport traces, so it is ready when shown; a released
  /// one drops them. A scene that a viewport will light with shadowed lamps makes their atlases as it opens.
  fn ingest_scenes(
    &mut self,
    mut scene_frames: HashMap<RenderSceneId, RenderSceneFrame>,
    encoder: &mut FrameEncoder,
  ) -> HashSet<RenderSceneId> {
    xrf_profiler::scope!("ingest scenes");

    let live: HashSet<RenderSceneId> = scene_frames.keys().copied().collect();
    let list_scenes = |is_asked: fn(&RenderViewOptions) -> bool| -> HashSet<RenderSceneId> {
      self
        .viewports
        .values()
        .filter(|viewport| is_asked(viewport.get_options()))
        .filter_map(|viewport| viewport.get_world().scene)
        .collect()
    };
    let shown: HashSet<RenderSceneId> = list_scenes(|_| true);
    let traced: HashSet<RenderSceneId> = list_scenes(RenderViewOptions::is_scene_traced);
    // A viewport may draw the scene it leaves until the next one is complete.
    let drawn: HashSet<RenderSceneId> = self
      .viewports
      .values()
      .filter_map(RenderViewport::get_shown_scene)
      .collect();
    let shadowed: HashSet<RenderSceneId> = list_scenes(|options| options.features.lights.is_shadowing());
    let Some(RunningGpu { gpu, .. }) = &mut self.running else {
      return live;
    };

    for (id, frame) in scene_frames.drain() {
      let is_kept: bool = !frame.is_released && !shown.contains(&id);
      let scene: &mut RenderScene = self.scenes.entry(id).or_insert_with(|| {
        xrf_profiler::scope!("new scene");

        RenderScene::new(
          &gpu.context.device,
          &gpu.view_layout,
          Arc::clone(&frame.source),
          frame.workers.clone(),
          frame.opened,
        )
      });
      let workers: LoadWorkers = frame.workers.clone();

      // Swept at once: a travel releases the level left, so what goes makes room for the next one, under its cover. A
      // preloaded level let go in play has no cover.
      self.is_sweep_due |= frame.is_released && !scene.level.is_released();

      // Assets the scene requests while advancing load at its level's priority.
      gpu.textures.load_with(&workers, |textures| {
        scene.level.advance(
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

      if shadowed.contains(&id) {
        scene.stage_light_shadows(&gpu.context.device);
      }

      // No view is left to do it as it stops casting them.
      if scene.level.is_released() && !drawn.contains(&id) {
        scene.light_shadows.release_maps();
      }

      // Created when a view starts tracing and dropped when none does.
      if traced.contains(&id) || (is_kept && !traced.is_empty()) {
        scene.level.update_trace(
          FrameUpload {
            device: &gpu.context.device,
            queue: &gpu.context.queue,
            encoder: &mut *encoder,
          },
          &mut self.time_slicer,
        );
      } else {
        scene.level.drop_trace();
      }
    }

    live
  }

  /// Switches each viewport to the scene it asks for.
  ///
  /// A level is shown at once. A scene of models only, or a level recreated after a restart, is shown once it is
  /// complete, with the previous scene drawn until then, so swapping a model never leaves the viewport empty.
  /// Between scenes the viewport keeps its view's resources for the next scene shown.
  fn show_asked_scenes(&mut self, now: Instant) {
    xrf_profiler::scope!("show scenes");

    let Some(RunningGpu { gpu, surfaces, .. }) = &self.running else {
      return;
    };
    let create_view = || {
      Box::new(SceneView::new(
        &gpu.context.device,
        &gpu.context.queue,
        &gpu.view_layout,
      ))
    };

    for viewport in self.viewports.values_mut() {
      let asked: Option<RenderSceneId> = viewport.get_world().scene;
      let shown: Option<RenderSceneId> = viewport.get_shown_scene();

      // A capture waiting for a scene that is no longer requested would wait forever.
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
        viewport.rest(create_view(), now);

        continue;
      };
      let Some(RenderScene { level: scene, .. }) = self.scenes.get(&asked) else {
        continue;
      };
      let is_held: bool = self.reopening.is_held(asked);
      let is_shown: bool = match is_held {
        true => self.reopening.release(asked, scene, &gpu.textures),
        false => shown.is_none() || scene.source.get_sector_count() > 0 || scene.is_ready(&gpu.textures),
      };

      // A swapchain created right after another backend released the window can present without the window showing it
      // until it is configured again, which is done as the restarted level appears.
      if is_held
        && is_shown
        && let Some(window) = surfaces.swapchains.get(&viewport.get_window())
      {
        window.configure_again();
      }

      if is_shown {
        viewport.show(asked, create_view());
      }
    }
  }

  /// Keeps the graph's idle resources while a level loads undrawn and no other view is drawn, so its first frame finds
  /// those of the level before.
  fn hold_idle_resources(&mut self) {
    let Some(RunningGpu { runtime, .. }) = &mut self.running else {
      return;
    };
    let is_awaited = |viewport: &RenderViewport| viewport.is_resting() || viewport.get_shown_scene().is_some();
    let is_drawn = |viewport: &RenderViewport| {
      viewport
        .get_shown_scene()
        .and_then(|scene| self.scenes.get(&scene))
        .is_some_and(|scene| !scene.level.is_drawing_skipped())
    };

    runtime
      .pool
      .hold_idle(self.viewports.values().any(is_awaited) && !self.viewports.values().any(is_drawn));
  }

  /// Drops scenes that are not in `live`, which the world still holds, and that no viewport shows.
  pub(super) fn retain_scenes(&mut self, live: &HashSet<RenderSceneId>) {
    let shown: HashSet<RenderSceneId> = self
      .viewports
      .values()
      .filter_map(RenderViewport::get_shown_scene)
      .collect();

    xrf_profiler::scope!("drop scenes");

    let held: usize = self.scenes.len();

    self.scenes.retain(|id, _| live.contains(id) || shown.contains(id));
    self.is_sweep_due |= self.scenes.len() < held;
    self.reopening.retain(live);
  }

  /// Updates the textures: sweeps the streaming pools when due, records staged uploads, advances animated
  /// sequences to the frame's time, and updates the weather's textures.
  fn keep_textures(&mut self, now: Instant, encoder: &mut FrameEncoder) {
    self.sweep_pools(now);

    let pace: TextureUploadPace = self.get_texture_pace();
    let held_time: Option<Duration> = self.viewports.values().find_map(RenderViewport::get_held_time);
    let Some(RunningGpu { gpu, .. }) = &mut self.running else {
      return;
    };

    {
      xrf_profiler::scope!("take textures");

      gpu.textures.take_loads(encoder, pace);
    }

    // todo: play the sequences by each scene's level clock, so a host's pause holds them as it holds the rest. All
    // scenes share them, so a capture that holds its time holds them all for its few frames.
    let played_at: Instant = held_time
      .and_then(|time| gpu.textures.get_sequences_start().checked_add(time))
      .unwrap_or(self.drawn_at);

    {
      xrf_profiler::scope!("texture sequences");

      gpu.textures.play(encoder, played_at);
    }

    xrf_profiler::scope!("weather textures");

    gpu.weather_textures.update(encoder);
  }

  /// Trims the streaming pools to sizes from the settings or the driver's budget, once every `POOL_SWEEP` and whenever
  /// a scene was released or dropped.
  ///
  /// Released scenes are evicted, the least recently shown first, down to `RELEASED_SCENES_MOST` and while their
  /// sectors exceed the geometry pool or their textures the texture pool. The world is told with the next feedback, and
  /// the textures an evicted scene alone samples go with it. Then the oldest unsampled textures go. When the driver
  /// reports the process over its budget, all released scenes, unsampled textures and idle transient textures are
  /// dropped.
  pub(super) fn sweep_pools(&mut self, now: Instant) {
    let Some(RunningGpu { gpu, runtime, .. }) = &mut self.running else {
      return;
    };

    if !self.is_sweep_due && now.duration_since(self.pools_swept) < POOL_SWEEP {
      return;
    }

    xrf_profiler::scope!("streaming pool sweep");

    self.pools_swept = now;
    self.is_sweep_due = false;

    let memory: Option<GpuMemoryBudget> = GpuMemoryBudget::read(&gpu.context.adapter);

    if gpu.context.is_working() {
      self.memory = memory;
    }

    let budget: Option<u64> = memory.as_ref().map(|memory| memory.budget);
    let is_short: bool = memory.is_some_and(|memory| memory.used > memory.budget);

    if is_short {
      runtime.pool.trim_idle(0);
    }

    for viewport in self.viewports.values_mut() {
      viewport.sweep_resting(now, is_short);
    }

    // What the driver budgets beyond everything but the textures.
    let available: Option<u64> = memory.map(|memory| {
      let others: u64 = memory.used.saturating_sub(gpu.textures.count_held());

      memory.budget.saturating_sub(others)
    });
    let texture_bytes: u64 = self.settings.streaming_pools.get_texture_bytes(available);

    self.texture_pool.resize(texture_bytes);
    gpu.texture_streamer.update_budget(texture_bytes, &gpu.textures);

    self
      .geometry_pool
      .resize(self.settings.streaming_pools.get_geometry_bytes(budget));

    // Counts the scenes that sample each slot, so a released scene is charged only for textures it alone uses.
    let mut samplers: HashMap<u32, u32> = HashMap::new();
    let scene_slots: Vec<(RenderSceneId, HashSet<u32>)> = self
      .scenes
      .iter()
      .map(|(id, scene)| (*id, scene.level.list_texture_slots().collect()))
      .collect();

    for slot in scene_slots.iter().flat_map(|(_, slots)| slots) {
      *samplers.entry(*slot).or_default() += 1;
    }

    let released: Vec<StreamingPoolCandidate<RenderSceneId, Option<Instant>, 2>> = scene_slots
      .iter()
      .filter(|(id, _)| self.scenes[id].level.is_released())
      .map(|(id, slots)| {
        let scene: &LevelScene = &self.scenes[id].level;
        let own: u64 = gpu
          .textures
          .count_bytes(slots.iter().filter(|slot| samplers[*slot] == 1));

        StreamingPoolCandidate {
          key: *id,
          // A level preloaded but never shown goes before any that was.
          last_used: scene.get_last_shown(),
          bytes: [scene.get_sector_bytes(), own],
        }
      })
      .collect();

    self
      .geometry_pool
      .hold(self.scenes.values().map(|scene| scene.level.get_sector_bytes()).sum());
    self.texture_pool.hold(gpu.textures.count_held());
    let held: HashMap<RenderSceneId, [u64; 2]> = released
      .iter()
      .map(|candidate| (candidate.key, candidate.bytes))
      .collect();

    let least: usize = if is_short {
      released.len()
    } else {
      released.len().saturating_sub(RELEASED_SCENES_MOST)
    };

    self.evicted_scenes = StreamingPool::evict(released, [&mut self.geometry_pool, &mut self.texture_pool], least)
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

    // An evicted scene samples its textures until the world drops it, so the sweep after that frees them.
    let (evicted, kept): (Vec<_>, Vec<_>) = scene_slots.iter().partition(|(id, _)| self.evicted_scenes.contains(id));
    let expired: Vec<u32> = evicted
      .iter()
      .flat_map(|(_, slots)| slots)
      .filter(|slot| !kept.iter().any(|(_, slots)| slots.contains(*slot)))
      .copied()
      .collect();
    let sampled: HashSet<u32> = samplers.into_keys().collect();
    let environments: HashSet<u32> = self
      .scenes
      .values()
      .flat_map(|scene| scene.level.list_environment_slots())
      .collect();

    gpu.textures.retain(&sampled, &mut self.texture_pool, is_short);
    gpu.textures.expire(expired);
    gpu.textures.get_environments_mut().retain(&environments);

    // Before evicted scenes are dropped, textures only they sample would still count as in use.
    if self.evicted_scenes.is_empty() {
      self.texture_pool.warn_overrun();
    }
  }

  /// Delivers readbacks of earlier frames without waiting for this one, and sends each viewport its reports: frame, GPU
  /// memory, graph and scene load.
  fn report_viewports(&mut self, now: Instant) {
    let hidden: HashSet<RenderViewportId> = self
      .viewports
      .iter()
      .filter(|(_, viewport)| !self.is_drawn(viewport))
      .map(|(id, _)| *id)
      .collect();
    let Some(RunningGpu {
      gpu,
      runtime,
      reflex,
      surfaces,
      ..
    }) = &mut self.running
    else {
      return;
    };

    // A lost device has nothing left to finish.
    if !gpu.context.is_lost() {
      xrf_profiler::scope!("poll device");

      let _ = gpu.context.device.poll(wgpu::PollType::Poll);
    }

    // Window passes belong to every viewport, so each reporting viewport gets their times.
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
    // The driver's report covers 64 frames, so it is read only when a report is due.
    let reported: Option<ReportedReflex> = is_any_due.then(|| ReportedReflex {
      is_pacing: reflex.is_pacing(),
      latency: reflex
        .read_latency(surfaces.get_low_latency_surface())
        .map(|report| report.game_to_render_latency),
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
        && let Some(RenderScene { level: scene, .. }) = self.scenes.get(&id)
      {
        let load: RenderLoadReport = scene.describe_load(id, &gpu.textures);
        // A view that does not exist yet, because its window was hidden since the scene appeared, has no cut to settle.
        let settle: ViewSettle = viewport
          .get_shown_view()
          .map_or_else(ViewSettle::default, SceneView::get_settle);

        viewport.get_page_mut().tell_load(load);
        viewport
          .get_page_mut()
          .tell_settle(settle, &load, hidden.contains(viewport_id));
      } else {
        viewport.get_page_mut().tell_hidden(hidden.contains(viewport_id));
      }
    }
  }

  /// Returns the report of `memory` and the texture and geometry `pools`, raising `peak_allocated` when exceeded.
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
