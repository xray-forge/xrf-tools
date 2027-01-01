use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_collections::VecDeque;
use xrf_renderer_contract::{RenderLoadFailure, StaticModel};
use xrf_streaming::{LoadHandle, LoadNode, LoadPriority, LoadWorkers, LoaderReceiver};

use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::streaming::objects::models::asked_visual::AskedVisual;
use crate::level::streaming::objects::models::model_batch::ModelBatch;
use crate::level::streaming::objects::models::model_load::ModelLoad;

/// Reader of object visuals by name and pose on the loader threads, in single-pose batches in request order.
///
/// Batches are submitted as the render thread takes models each frame. They run under their own handle within the
/// level's, so dropping the reader drops the batches not started yet.
pub(crate) struct ModelReader {
  source: Arc<dyn WorldLevelSource>,
  workers: LoadWorkers,
  /// Detail level to pack at along the collapse chain: zero is finest, one coarsest.
  detail: f32,
  /// Requested visuals not yet batched, in request order.
  asked: VecDeque<AskedVisual>,
  /// Number of requested visuals, which numbers the next one's colour.
  count: u32,
  sender: Sender<ModelBatch>,
  receiver: LoaderReceiver<ModelBatch>,
  /// Batches submitted, and batches taken.
  submitted: u32,
  taken: u32,
  /// Visuals requested by the batches taken so far.
  answered: u32,
  /// Taken models not yet handed out, in read order.
  landed: VecDeque<ModelLoad>,
  /// Visuals that are unreadable, or drawn as a placeholder, each once.
  failures: Arc<Mutex<Vec<RenderLoadFailure>>>,
  /// Handle of the batches, released on drop.
  _handle: LoadHandle,
}

impl ModelReader {
  /// Visuals per loader batch: enough to share reads, few enough that objects appear while the rest load.
  const VISUALS_PER_BATCH: usize = 16;

  pub(crate) fn new(source: Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let handle: LoadHandle = workers.create_handle();

    Self {
      source,
      workers: workers.with_handle(&handle),
      detail: 0.0,
      asked: VecDeque::new(),
      count: 0,
      sender,
      receiver,
      submitted: 0,
      taken: 0,
      answered: 0,
      landed: VecDeque::new(),
      failures: Arc::new(Mutex::new(Vec::new())),
      _handle: handle,
    }
  }

  /// Sets the collapse chain level for visuals requested from now on.
  pub(crate) fn set_detail(&mut self, detail: f32) {
    self.detail = detail;
  }

  /// Requests one more visual and pose; call it once for each.
  pub(crate) fn ask(&mut self, name: WorldObjectModel) {
    self.asked.push_back(AskedVisual {
      name,
      color: self.count as u16,
    });
    self.count += 1;
  }

  /// Lists the visuals so far that are unreadable, or drawn as a placeholder.
  pub(crate) fn list_failures(&self) -> Vec<RenderLoadFailure> {
    self.failures.lock().unwrap_or_else(PoisonError::into_inner).clone()
  }

  /// Returns the number of requested visuals.
  pub(crate) fn get_total(&self) -> u32 {
    self.count
  }

  /// Counts the requested visuals that failed or whose model was handed out; it never decreases.
  pub(crate) fn count_read(&self) -> u32 {
    self.answered - self.landed.len() as u32
  }

  /// Returns whether every requested visual was read or failed and every model handed out.
  pub(crate) fn is_done(&self) -> bool {
    self.asked.is_empty() && self.taken == self.submitted && self.landed.is_empty()
  }

  /// Takes up to `limit` models finished since the last call, and submits the visuals requested since.
  pub(crate) fn take(&mut self, limit: usize) -> Vec<ModelLoad> {
    for batch in self.receiver.try_iter() {
      self.taken += 1;
      self.answered += batch.asked;
      self.landed.extend(batch.models);
    }

    let count: usize = limit.min(self.landed.len());
    let taken: Vec<ModelLoad> = self.landed.drain(..count).collect();

    self.submit();

    taken
  }

  /// Adds those of `failures` that are not in `known`. One drawn as a placeholder is read again each time it comes back.
  fn add_failures(known: &Mutex<Vec<RenderLoadFailure>>, failures: impl IntoIterator<Item = RenderLoadFailure>) {
    let mut known: MutexGuard<'_, Vec<RenderLoadFailure>> = known.lock().unwrap_or_else(PoisonError::into_inner);

    for failure in failures {
      if !known.contains(&failure) {
        known.push(failure);
      }
    }
  }

  /// Submits the requested visuals in batches.
  fn submit(&mut self) {
    while !self.asked.is_empty() {
      // A batch has one pose, so it takes the following requests that share the first one's.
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
      let failures: Arc<Mutex<Vec<RenderLoadFailure>>> = Arc::clone(&self.failures);

      let inputs: Vec<LoadNode<()>> = self.source.launch_inputs(&self.workers, WorldLevelRead::Models);

      self.submitted += 1;
      self.workers.after(&[&inputs], move |workers| {
        workers.submit(LoadPriority::Normal, move || {
          xrf_profiler::scope!("read models");

          let names: Vec<String> = batch.iter().map(|visual| visual.name.visual.to_string()).collect();

          let read = if is_animated {
            source.read_skinned_models(&names)
          } else {
            source.read_spawn_models(&names, pose.as_deref())
          };

          let answer: ModelBatch = match read {
            Ok(mut models) => {
              Self::add_failures(&failures, std::mem::take(&mut models.failures));

              let loads: Vec<ModelLoad> = models
                .models
                .into_iter()
                .filter_map(|model| {
                  let visual: &AskedVisual = batch.iter().find(|visual| *visual.name.visual == *model.name)?;

                  Some(ModelLoad {
                    model: StaticModel::pack_at(&model.package, &model.materials, visual.color, detail),
                    name: visual.name.clone(),
                    skeleton: model.skeleton,
                  })
                })
                .collect();

              ModelBatch {
                asked: names.len() as u32,
                models: loads,
              }
            }
            Err(error) => {
              let asked: u32 = names.len() as u32;

              log::warn!("Spawned models cannot be drawn: {error}");
              Self::add_failures(
                &failures,
                names.into_iter().map(|name| RenderLoadFailure {
                  name,
                  reason: error.to_string(),
                }),
              );

              ModelBatch {
                asked,
                ..ModelBatch::default()
              }
            }
          };

          let _ = sender.send(answer);
        });
      });
    }
  }
}
