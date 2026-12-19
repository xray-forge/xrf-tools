use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use xrf_renderer_contract::{LoaderReceiver, RenderLoadFailure, RenderSpawnLighting, RenderWorkers, StaticModel};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_in_flight_limit::LoaderInFlightLimit;
use crate::level::streaming::objects::models::asked_visual::AskedVisual;
use crate::level::streaming::objects::models::model_batch::ModelBatch;
use crate::level::streaming::objects::models::model_load::ModelLoad;
use crate::level::streaming::objects::models::model_name::ModelName;

/// Reads scene object visuals on loader threads by name and pose, in single-pose batches in request order, at most the
/// pool's width in flight (`LoaderInFlightLimit`). New batches start as the render thread takes models each frame;
/// dropping it cancels unstarted batches.
pub(crate) struct ModelReader {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  /// Collapse chain level to pack at: zero finest, one coarsest.
  detail: f32,
  /// Requested visuals not yet batched, in request order.
  asked: VecDeque<AskedVisual>,
  /// Number of requested visuals, which numbers the next colour.
  count: u32,
  sender: Sender<ModelBatch>,
  receiver: LoaderReceiver<ModelBatch>,
  /// Started batches and how many finished.
  in_flight: LoaderInFlightLimit,
  /// Batches sent and taken.
  sent: Arc<AtomicU32>,
  taken: u32,
  /// Visuals the taken batches were asked for.
  answered: u32,
  /// Taken models not yet handed out, in read order.
  landed: VecDeque<ModelLoad>,
  is_cancelled: Arc<AtomicBool>,
  /// Unreadable visuals.
  failures: Arc<Mutex<Vec<RenderLoadFailure>>>,
}

impl ModelReader {
  /// Visuals per loader batch: enough to estimate lighting for many at once, few enough that objects appear while the
  /// rest load.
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
      in_flight: LoaderInFlightLimit::new(workers, 1),
      sent: Arc::new(AtomicU32::new(0)),
      taken: 0,
      answered: 0,
      landed: VecDeque::new(),
      is_cancelled: Arc::new(AtomicBool::new(false)),
      failures: Arc::new(Mutex::new(Vec::new())),
    }
  }

  /// Packs visuals requested from now on at `detail` down their collapse chains.
  pub(crate) fn set_detail(&mut self, detail: f32) {
    self.detail = detail;
  }

  /// Requests one more visual and pose; callers request each once.
  pub(crate) fn ask(&mut self, name: ModelName) {
    self.asked.push_back(AskedVisual {
      name,
      color: self.count as u16,
    });
    self.count += 1;
  }

  /// Lists unreadable visuals so far.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    self.failures.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Number of requested visuals.
  pub(crate) fn get_total(&self) -> u32 {
    self.count
  }

  /// Number of requested visuals read or failed whose model, if any, was handed out; it never falls.
  pub(crate) fn count_read(&self) -> u32 {
    self.answered - self.landed.len() as u32
  }

  /// Returns whether every requested visual was read or failed and every model handed out.
  pub(crate) fn is_done(&self) -> bool {
    self.asked.is_empty()
      && self.in_flight.is_landed()
      && self.sent.load(Ordering::Acquire) == self.taken
      && self.landed.is_empty()
  }

  /// Takes up to `limit` models finished since the last call, appending taken batches' lighting to `lighting`, and
  /// starts as many new batches as finished.
  pub(crate) fn take(&mut self, limit: usize, lighting: &mut Vec<RenderSpawnLighting>) -> Vec<ModelLoad> {
    for batch in self.receiver.try_iter() {
      self.taken += 1;
      self.answered += batch.asked;
      self.landed.extend(batch.models);
      lighting.extend(batch.lighting);
    }

    let count: usize = limit.min(self.landed.len());
    let taken: Vec<ModelLoad> = self.landed.drain(..count).collect();

    self.refill();

    taken
  }

  /// Starts batches until the pool's width is in flight.
  fn refill(&mut self) {
    while !self.asked.is_empty()
      && let Some(finished) = self.in_flight.start()
    {
      // A batch is read in one pose, so it takes the asks of the first one's pose that follow it.
      let (pose, is_animated) = self
        .asked
        .front()
        .map(|visual| (visual.name.pose.clone(), visual.name.is_animated))
        .unwrap_or_default();
      let count: usize = self
        .asked
        .iter()
        .take(Self::VISUALS_PER_BATCH)
        .take_while(|visual| visual.name.pose == pose && visual.name.is_animated == is_animated)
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

          let read = if is_animated {
            source.read_skinned_models(&names)
          } else {
            source.read_spawn_models(&names, pose.as_deref())
          };

          let answer: ModelBatch = match read {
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

              ModelBatch {
                asked: names.len() as u32,
                models: loads,
                lighting: models.lighting,
              }
            }
            Err(error) => {
              let asked: u32 = names.len() as u32;

              log::warn!("Spawned models cannot be drawn: {error}");
              failures
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend(names.into_iter().map(|name| RenderLoadFailure {
                  name,
                  reason: error.to_string(),
                }));

              ModelBatch {
                asked,
                ..ModelBatch::default()
              }
            }
          };

          // Counted before it is sent, so the reader never sees it taken before it was sent.
          sent.fetch_add(1, Ordering::AcqRel);

          let _ = sender.send(answer);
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
