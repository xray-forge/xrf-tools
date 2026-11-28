use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use xrf_renderer::{LoaderReceiver, RenderLoadFailure, RenderSpawnLighting, RenderWorkers, StaticModel};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_flight::LoaderFlight;
use crate::level::streaming::objects::models::asked_visual::AskedVisual;
use crate::level::streaming::objects::models::model_batch::ModelBatch;
use crate::level::streaming::objects::models::model_load::ModelLoad;
use crate::level::streaming::objects::models::model_name::ModelName;

/// Reads the visuals a scene's objects stand as on the loader threads, by name and pose, in batches side by side in the
/// order asked, each batch of one pose, no more than the pool's width of them running or queued at once
/// (`LoaderFlight`), each model packed for the render thread; the next batches start as the render thread takes models,
/// once a frame. Dropped, it lets go of the batches not started yet.
pub(crate) struct ModelReader {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  /// How far down each model's collapse chain to pack it: zero its finest level, one its coarsest.
  detail: f32,
  /// The visuals asked and not in a batch yet, in the order asked.
  asked: VecDeque<AskedVisual>,
  /// How many visuals were asked, which numbers the next one's colour.
  count: u32,
  sender: Sender<ModelBatch>,
  receiver: LoaderReceiver<ModelBatch>,
  /// The batches started and how many of them finished.
  flight: LoaderFlight,
  /// Batches sent, and taken.
  sent: Arc<AtomicU32>,
  taken: u32,
  /// The models of the batches taken not handed out yet, in the order read.
  landed: VecDeque<ModelLoad>,
  is_cancelled: Arc<AtomicBool>,
  /// The visuals that could not be read.
  failures: Arc<Mutex<Vec<RenderLoadFailure>>>,
}

impl ModelReader {
  /// Visuals a loader thread reads in one batch: enough that the level's lighting is estimated for many at once, few
  /// enough that objects appear while the rest are read.
  const VISUALS_PER_BATCH: usize = 16;

  pub(crate) fn new(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      source,
      workers: workers.clone(),
      detail: 0.0,
      asked: VecDeque::new(),
      count: 0,
      sender,
      receiver,
      flight: LoaderFlight::new(workers),
      sent: Arc::new(AtomicU32::new(0)),
      taken: 0,
      landed: VecDeque::new(),
      is_cancelled: Arc::new(AtomicBool::new(false)),
      failures: Arc::new(Mutex::new(Vec::new())),
    }
  }

  /// Packs the models of the visuals asked from now on at `detail` down their collapse chains.
  pub(crate) fn set_detail(&mut self, detail: f32) {
    self.detail = detail;
  }

  /// Reads one more visual in its pose, after those asked before; the caller asks each once.
  pub(crate) fn ask(&mut self, name: ModelName) {
    self.asked.push_back(AskedVisual {
      name,
      color: self.count as u16,
    });
    self.count += 1;
  }

  /// The visuals that could not be read so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    self.failures.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Whether every visual asked has been read, or could not be, and every model read handed out.
  pub(crate) fn is_done(&self) -> bool {
    self.asked.is_empty()
      && self.flight.is_landed()
      && self.sent.load(Ordering::Acquire) == self.taken
      && self.landed.is_empty()
  }

  /// The models finished since the last call, at most `limit` of them, the lighting of every batch taken appended to
  /// `lighting`; starts as many more batches as finished.
  pub(crate) fn take(&mut self, limit: usize, lighting: &mut Vec<RenderSpawnLighting>) -> Vec<ModelLoad> {
    for batch in self.receiver.try_iter() {
      self.taken += 1;
      self.landed.extend(batch.models);
      lighting.extend(batch.lighting);
    }

    let count: usize = limit.min(self.landed.len());
    let taken: Vec<ModelLoad> = self.landed.drain(..count).collect();

    self.refill();

    taken
  }

  /// Starts the next batches of the visuals asked while the pool's width of them are not read.
  fn refill(&mut self) {
    while !self.asked.is_empty()
      && let Some(finished) = self.flight.start()
    {
      // A batch is read in one pose, so it takes the asks of the first one's pose that follow it.
      let pose: Option<Arc<str>> = self.asked.front().and_then(|visual| visual.name.pose.clone());
      let count: usize = self
        .asked
        .iter()
        .take(Self::VISUALS_PER_BATCH)
        .take_while(|visual| visual.name.pose == pose)
        .count();
      let batch: Vec<AskedVisual> = self.asked.drain(..count).collect();
      let (source, sender, detail) = (Arc::clone(&self.source), self.sender.clone(), self.detail);
      let (sent, is_cancelled, failures) = (
        Arc::clone(&self.sent),
        Arc::clone(&self.is_cancelled),
        Arc::clone(&self.failures),
      );

      self.workers.spawn(move || {
        if !is_cancelled.load(Ordering::Acquire) {
          let names: Vec<String> = batch.iter().map(|visual| visual.name.visual.to_string()).collect();

          match source.read_spawn_models(&names, pose.as_deref()) {
            Ok(mut models) => {
              failures
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend(std::mem::take(&mut models.failures));

              let loads: Vec<ModelLoad> = models
                .models
                .into_iter()
                .filter_map(|model| {
                  let visual: &AskedVisual = batch.iter().find(|visual| *visual.name.visual == *model.name)?;

                  Some(ModelLoad {
                    model: StaticModel::pack_at(&model.package, &model.surfaces, visual.color, detail),
                    name: visual.name.clone(),
                    skeleton: model.skeleton,
                  })
                })
                .collect();

              // Counted before it is sent, so the reader never sees it taken before it was sent.
              sent.fetch_add(1, Ordering::AcqRel);

              let _ = sender.send(ModelBatch {
                models: loads,
                lighting: models.lighting,
              });
            }
            Err(error) => {
              log::warn!("Spawned models cannot be drawn: {error}");
              failures
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend(names.into_iter().map(|name| RenderLoadFailure {
                  name,
                  reason: error.to_string(),
                }));
            }
          }
        }

        finished.fetch_add(1, Ordering::AcqRel);
      });
    }
  }
}

impl Drop for ModelReader {
  fn drop(&mut self) {
    self.is_cancelled.store(true, Ordering::Release);
  }
}
