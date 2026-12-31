use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_renderer_contract::RenderSceneId;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers};

use crate::scene::texture::streaming::streamed_texture::StreamedTexture;
use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::streaming::texture_streaming_request::TextureStreamingRequest;
use crate::scene::texture::streaming::texture_streaming_scene::TextureStreamingScene;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;
use crate::scene::texture::texture_cache::TextureCache;

/// Scene the footprints were measured in: how much of it was loaded, and its views.
#[derive(Clone, Debug)]
struct MeasuredScene {
  scene: RenderSceneId,
  sectors: usize,
  views: Vec<TextureStreamingView>,
}

/// Streamer of the levels' textures, which keeps resident only the mips the views need.
///
/// A loader thread measures each texture's footprint over the shown levels whenever a view moves or a level loads more,
/// and the render thread then chooses the mips by the texture's size. Over the texture budget, mips give way in the
/// order of `BUDGET_STEPS`.
#[derive(Default)]
pub(crate) struct TextureStreamer {
  /// Scenes of the last measurement, finished or running.
  measured: Vec<MeasuredScene>,
  task: Option<LoadNode<Arc<HashMap<u32, TextureFootprint>>>>,
  /// Smallest footprint on each texture slot by the last finished measurement.
  footprints: Arc<HashMap<u32, TextureFootprint>>,
  /// Whether the mips must be chosen again.
  is_selection_due: bool,
  /// Revision of the cache at the last choice (`TextureCache::get_revision`).
  revision: u64,
  /// Whether the views were measured since the last choice, so mips that could not be loaded are tried again.
  is_retry_due: bool,
  /// Bytes the level textures may take; `None` for no limit.
  budget: Option<u64>,
  /// Budgets passed over in a row while mips were changing.
  held_budgets: u32,
  /// Steps taken to fit the budget: first the keep margin and what no shown level uses go, then each step drops a mip of
  /// every texture.
  budget_step: u32,
  /// Whether it warned of dropped mips since the textures last fitted whole.
  has_warned: bool,
}

impl TextureStreamer {
  /// Most steps toward the budget: without the keep margin, then mips dropped from every texture, by when one of
  /// 16,384 texels is at `TextureCache::MIN_STREAMED_SIZE`.
  const BUDGET_STEPS: u32 = 6;
  /// Share of the budget, in percent, the textures must fit in before a step is taken back.
  const RECOVERY_PERCENT: u64 = 95;

  /// Most budgets in a row that wait for the mips to settle, so one that shrinks holds even for a view never at rest.
  const HELD_BUDGETS_MOST: u32 = 3;

  /// Sets the `budget` last measured for the level `textures`.
  ///
  /// Changing mips are in memory twice, which the budget must not answer with fewer, so one measured meanwhile waits.
  pub(crate) fn update_budget(&mut self, budget: u64, textures: &TextureCache) {
    if !textures.has_settled_mips() && self.held_budgets < Self::HELD_BUDGETS_MOST {
      self.held_budgets += 1;

      return;
    }

    self.held_budgets = 0;
    self.set_budget(budget);
  }

  /// Sets the bytes the level textures may take.
  pub(crate) fn set_budget(&mut self, budget: u64) {
    self.is_selection_due |= self.budget != Some(budget);
    self.budget = Some(budget);
  }

  /// Takes the finished measurement, starts the next one on `workers` when the last does not serve the `requests` of
  /// every shown level, and chooses the mips of `textures` again when anything they depend on changed.
  pub(crate) fn update(
    &mut self,
    textures: &mut TextureCache,
    workers: &LoadWorkers,
    requests: Vec<TextureStreamingRequest<'_>>,
  ) {
    if let Some(task) = self.task.take_if(|task| !task.is_pending()) {
      // One that settled with nothing was dropped with its workers, so the scenes are measured again.
      match task.get() {
        Some(footprints) => self.footprints = Arc::clone(footprints),
        None => self.measured.clear(),
      }

      self.is_selection_due = true;
      self.is_retry_due = true;
    }

    if self.task.is_none() && !self.is_measured(&requests) {
      self.measure(workers, requests);
    }

    let revision: u64 = textures.get_revision();

    if self.is_selection_due || revision != self.revision {
      self.is_selection_due = false;
      self.revision = revision;
      self.select(textures);
    }
  }

  /// Returns whether the views have every mip they need, bound for their draws.
  pub(crate) fn is_settled(&self, textures: &TextureCache) -> bool {
    self.task.is_none() && !self.is_selection_due && textures.has_settled_mips()
  }

  /// Returns whether the last measurement still serves the `requests`.
  fn is_measured(&self, requests: &[TextureStreamingRequest<'_>]) -> bool {
    self.measured.len() == requests.len()
      && self.measured.iter().zip(requests).all(|(measured, request)| {
        measured.scene == request.scene
          && measured.sectors == request.statics.count_sectors()
          && measured.views.len() == request.views.len()
          && request
            .views
            .iter()
            .zip(&measured.views)
            .all(|(view, last)| view.is_served_by(last))
      })
  }

  /// Starts measuring the footprints of the textures in the `requests`' levels on a loader thread.
  fn measure(&mut self, workers: &LoadWorkers, requests: Vec<TextureStreamingRequest<'_>>) {
    self.measured = requests
      .iter()
      .map(|request| MeasuredScene {
        scene: request.scene,
        sectors: request.statics.count_sectors(),
        views: request.views.clone(),
      })
      .collect();

    let scenes: Vec<TextureStreamingScene> = requests
      .into_iter()
      .map(|request| request.statics.get_streaming_scene(request.views))
      .collect();

    self.task = Some(
      workers.launch(LoadPriority::Critical, "texture streaming", &[], move || {
        xrf_profiler::scope!("measure texture footprints");

        let mut footprints: HashMap<u32, TextureFootprint> = HashMap::new();

        for scene in &scenes {
          scene.measure(&mut footprints);
        }

        Arc::new(footprints)
      }),
    );
  }

  /// Chooses the first mip of every streamed texture: the one its footprint selects, by as few budget steps as fit.
  fn select(&mut self, textures: &mut TextureCache) {
    xrf_profiler::scope!("select texture mips");

    let streamed: Vec<StreamedTexture> = textures.list_streamed().collect();
    let resident: u64 = streamed.iter().map(|texture| texture.bytes).sum();
    let budget: u64 = self.budget.map_or(u64::MAX, |budget| {
      budget.saturating_sub(textures.count_used().saturating_sub(resident))
    });
    let estimate_bytes = |step: u32| -> u64 {
      streamed
        .iter()
        .map(|texture| texture.estimate_bytes(self.choose_mip(texture, step)))
        .sum()
    };
    let is_fitting = |step: u32| {
      let limit: u64 = if step < self.budget_step {
        budget / 100 * Self::RECOVERY_PERCENT
      } else {
        budget
      };

      estimate_bytes(step) <= limit
    };
    let step: u32 = (0..Self::BUDGET_STEPS)
      .find(|step| is_fitting(*step))
      .unwrap_or(Self::BUDGET_STEPS);
    // First reads on their way are not among the streamed textures yet, so the budget must have room for as many as are
    // staged at once. Without it a texture is first read at its least size, and grows once it fits.
    let has_room: bool = step == 0 && estimate_bytes(0).saturating_add(LoadWorkers::STAGING_BUDGET) <= budget;

    if step > 1 && !self.has_warned {
      log::warn!(
        "The level textures pass their budget of {:.0} MiB, so they are drawn with fewer mips",
        self.budget.unwrap_or_default() as f64 / 1_048_576.0
      );
    }

    self.has_warned = step > 0 && (self.has_warned || step > 1);
    self.budget_step = step;
    textures.set_footprints(if has_room {
      Arc::clone(&self.footprints)
    } else {
      Arc::default()
    });

    for texture in &streamed {
      let mip: u32 = self.choose_mip(texture, step);

      if mip != texture.mip && (self.is_retry_due || !texture.has_failed) {
        textures.stream(texture.slot, texture.chain.get_size(mip));
      }
    }

    self.is_retry_due = false;
  }

  /// Returns the first mip a texture should have at a budget `step`. Without one, it is the resident mip as far as it is
  /// neither coarser than the views need nor finer than they may keep.
  ///
  /// A texture of no shown level, such as the one just left, then stays as it is.
  fn choose_mip(&self, texture: &StreamedTexture, step: u32) -> u32 {
    let measured: Option<TextureFootprint> = self.footprints.get(&texture.slot).copied();

    if step == 0 && measured.is_none() {
      return texture.mip;
    }

    let footprint: TextureFootprint = measured.unwrap_or(TextureFootprint::NONE);
    let load: u32 = TextureFootprint::find_mip(footprint.load, &texture.chain);
    let keep: u32 = TextureFootprint::find_mip(footprint.keep, &texture.chain);
    let mip: u32 = match step {
      0 => texture.mip.max(keep).min(load),
      _ => load + step - 1,
    };

    mip.clamp(texture.limit_mip, texture.get_coarsest_mip())
  }
}
