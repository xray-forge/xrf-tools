use std::sync::{Arc, OnceLock};

use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderPlacedLight, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::{LoadPriority, LoadWorkers};
use xrf_visual::LightDescription;

use crate::host::object::world_host_object_light::WorldHostObjectLight;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::streaming::objects::lights::object_light_read::ObjectLightRead;
use crate::level::streaming::objects::lights::placed_object_light::PlacedObjectLight;

/// Lights of a host's objects, which stand in the scene while their objects are listed.
///
/// Each light is read once on the workers, for its bone, colour animation and projector, and is kept for the objects
/// that give the same one. An object's light waits for its own read alone, not for the object's model.
pub(crate) struct ObjectLights {
  source: Arc<dyn WorldLevelSource>,
  workers: LoadWorkers,
  reads: Vec<Arc<ObjectLightRead>>,
  /// Reads that no job was started for yet.
  asked: Vec<Arc<ObjectLightRead>>,
  placed: HashMap<WorldObjectKey, PlacedObjectLight>,
  /// Buffer the next listing is merged into, then swapped.
  merged: HashMap<WorldObjectKey, PlacedObjectLight>,
  /// Lights in the scene whose objects are gone.
  leaving: Vec<ProxyHandle<RenderPlacedLight>>,
  /// Whether any placed light may not be settled.
  is_unsettled: bool,
}

impl ObjectLights {
  pub(crate) fn new(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      source: Arc::clone(source),
      workers: workers.clone(),
      reads: Vec::new(),
      asked: Vec::new(),
      placed: HashMap::new(),
      merged: HashMap::new(),
      leaving: Vec::new(),
      is_unsettled: false,
    }
  }

  /// Reads every light again from `source`, a newer source of the same level. Those in the scene stay as they are until
  /// they were read.
  pub(crate) fn reload(&mut self, source: &Arc<dyn WorldLevelSource>) {
    self.source = Arc::clone(source);
    self.asked.clear();

    for read in std::mem::take(&mut self.reads) {
      self.ask(&read.light);
    }

    for placed in self.placed.values_mut() {
      if let Some(read) = self.reads.iter().find(|read| read.light == placed.read.light) {
        placed.read = Arc::clone(read);
        placed.is_settled = false;
        self.is_unsettled = true;
      }
    }
  }

  /// Reads `lights` before the objects that give them are listed.
  pub(crate) fn preload(&mut self, lights: &[WorldObjectLight]) {
    for light in lights {
      self.ask(light);
    }
  }

  /// Returns whether every light asked for was read.
  pub(crate) fn is_done(&self) -> bool {
    self.reads.iter().all(|read| read.described.get().is_some())
  }

  /// Replaces the listed objects' lights with `hosted`. One that an object still gives stays in the scene.
  pub(crate) fn merge(&mut self, hosted: impl IntoIterator<Item = WorldHostObjectLight>) {
    for WorldHostObjectLight { key, light, transform } in hosted {
      let placed: PlacedObjectLight = match self.placed.remove(&key) {
        Some(placed) if placed.read.light == light => PlacedObjectLight {
          is_settled: placed.is_settled && placed.transform == transform,
          transform,
          ..placed
        },
        replaced => {
          self
            .leaving
            .extend(replaced.into_iter().flat_map(|replaced| replaced.handles));

          PlacedObjectLight {
            read: self.ask(&light),
            transform,
            handles: Vec::new(),
            is_settled: false,
          }
        }
      };

      self.is_unsettled |= !placed.is_settled;
      self.merged.insert(key, placed);
    }

    self
      .leaving
      .extend(self.placed.drain().flat_map(|(_, gone)| gone.handles));
    std::mem::swap(&mut self.placed, &mut self.merged);
  }

  /// Moves the light of the object `moved`, if it gives one.
  pub(crate) fn follow(&mut self, moved: &WorldHostTransform) {
    if let Some(placed) = self.placed.get_mut(&moved.key)
      && placed.transform != moved.transform
    {
      placed.transform = moved.transform;
      placed.is_settled = false;
      self.is_unsettled = true;
    }
  }

  /// Removes the lights whose objects are gone, places and moves those that were read, and starts reading the new ones
  /// in one job. `handles` allocates every light placed in the scene.
  pub(crate) fn post(&mut self, updates: &mut Vec<RenderSceneUpdate>, handles: &mut ProxyAllocator<RenderPlacedLight>) {
    for handle in self.leaving.drain(..) {
      handles.free(handle);
      updates.push(RenderSceneUpdate::RemoveLight(handle));
    }

    if !self.asked.is_empty() {
      self.read_asked();
    }

    if !std::mem::take(&mut self.is_unsettled) {
      return;
    }

    for placed in self.placed.values_mut().filter(|placed| !placed.is_settled) {
      let Some(lights) = placed.read.described.get() else {
        self.is_unsettled = true;

        continue;
      };

      // A light read again may have fewer than it had.
      for handle in placed.handles.drain(lights.len().min(placed.handles.len())..) {
        handles.free(handle);
        updates.push(RenderSceneUpdate::RemoveLight(handle));
      }

      placed.handles.resize_with(lights.len(), || handles.allocate());
      placed.is_settled = true;
      updates.extend(
        placed
          .handles
          .iter()
          .zip(lights)
          .map(|(handle, light)| RenderSceneUpdate::SetLight {
            handle: *handle,
            light: light.placed_at(&placed.transform),
          }),
      );
    }
  }

  /// Returns the read of `light`, asked for the first time it is needed.
  fn ask(&mut self, light: &WorldObjectLight) -> Arc<ObjectLightRead> {
    if let Some(read) = self.reads.iter().find(|read| read.light == *light) {
      return Arc::clone(read);
    }

    let read: Arc<ObjectLightRead> = Arc::new(ObjectLightRead {
      light: light.clone(),
      described: OnceLock::new(),
    });

    self.reads.push(Arc::clone(&read));
    self.asked.push(Arc::clone(&read));

    read
  }

  /// Starts the job that reads the lights asked for. Those that cannot be read light nothing.
  fn read_asked(&mut self) {
    let asked: Vec<Arc<ObjectLightRead>> = std::mem::take(&mut self.asked);
    let source: Arc<dyn WorldLevelSource> = Arc::clone(&self.source);

    self.workers.after(
      &[&self.source.launch_inputs(&self.workers, WorldLevelRead::Lights)],
      move |workers| {
        workers.submit(LoadPriority::Normal, move || {
          xrf_profiler::scope!("read object lights");

          let lights: Vec<WorldObjectLight> = asked.iter().map(|read| read.light.clone()).collect();
          let mut described = source
            .read_object_lights(&lights)
            .inspect_err(|error| log::warn!("{} lights of objects cannot be drawn: {error}", lights.len()))
            .unwrap_or_default()
            .into_iter();

          for read in asked {
            let lights: Vec<LightDescription> = described.next().unwrap_or_default();

            read.described.get_or_init(|| lights);
          }
        });
      },
    );
  }
}
