use std::collections::HashMap;

use xrf_renderer_core::{ProxyHandle, ProxyStore};

use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;

/// The spawned objects standing in a static scene, found by their handle, by the spawned object they are and by the
/// place they stand at, and the movable ones listed apart.
#[derive(Default)]
pub(crate) struct StaticObjects {
  store: ProxyStore<StaticObjectProxy>,
  by_object: HashMap<u32, ProxyHandle<StaticObjectProxy>>,
  by_place: HashMap<u32, ProxyHandle<StaticObjectProxy>>,
  movable: Vec<ProxyHandle<StaticObjectProxy>>,
}

impl StaticObjects {
  pub(crate) fn get(&self, handle: ProxyHandle<StaticObjectProxy>) -> Option<&StaticObjectProxy> {
    self.store.get(handle)
  }

  pub(crate) fn get_mut(&mut self, handle: ProxyHandle<StaticObjectProxy>) -> Option<&mut StaticObjectProxy> {
    self.store.get_mut(handle)
  }

  /// The object standing as a spawned object, where one does.
  pub(crate) fn find(&self, object: u32) -> Option<&StaticObjectProxy> {
    self.store.get(*self.by_object.get(&object)?)
  }

  /// The object standing at a place, where one does.
  pub(crate) fn find_at(&self, place: u32) -> Option<&StaticObjectProxy> {
    self.store.get(*self.by_place.get(&place)?)
  }

  #[cfg(test)]
  pub(crate) fn contains(&self, object: u32) -> bool {
    self.by_object.contains_key(&object)
  }

  pub(crate) fn as_slice(&self) -> &[StaticObjectProxy] {
    self.store.as_slice()
  }

  pub(crate) fn iter(&self) -> impl Iterator<Item = (ProxyHandle<StaticObjectProxy>, &StaticObjectProxy)> {
    self.store.iter()
  }

  /// The movable objects, without walking the static ones.
  pub(crate) fn list_movable(&self) -> impl Iterator<Item = (ProxyHandle<StaticObjectProxy>, &StaticObjectProxy)> {
    self
      .movable
      .iter()
      .filter_map(|handle| Some((*handle, self.store.get(*handle)?)))
  }

  /// How many objects are movable.
  pub(crate) fn get_movable_count(&self) -> usize {
    self.movable.len()
  }

  /// The objects standing as a model.
  pub(crate) fn list_standing(&self, model: ProxyHandle<StaticModelProxy>) -> Vec<ProxyHandle<StaticObjectProxy>> {
    self
      .store
      .iter()
      .filter(|(_, object)| object.model == model)
      .map(|(handle, _)| handle)
      .collect()
  }

  /// Whether the handle's slot holds an object already, which `insert` would refuse.
  pub(crate) fn is_held(&self, handle: ProxyHandle<StaticObjectProxy>) -> bool {
    self.store.is_held(handle)
  }

  /// Puts an object at its handle; answers the one standing as the same spawned object before, which it replaces.
  pub(crate) fn insert(
    &mut self,
    handle: ProxyHandle<StaticObjectProxy>,
    object: StaticObjectProxy,
  ) -> Option<ProxyHandle<StaticObjectProxy>> {
    let (index, place): (u32, u32) = (object.object, object.place.get_offset());

    if object.mobility == StaticModelMobility::Movable {
      self.movable.push(handle);
    }

    self.store.insert(handle, object);
    self.by_place.insert(place, handle);

    self.by_object.insert(index, handle)
  }

  /// Takes an object out, answering it; none for one already gone.
  pub(crate) fn remove(&mut self, handle: ProxyHandle<StaticObjectProxy>) -> Option<StaticObjectProxy> {
    let object: StaticObjectProxy = self.store.remove(handle)?;

    if self.by_object.get(&object.object) == Some(&handle) {
      self.by_object.remove(&object.object);
    }

    self.by_place.remove(&object.place.get_offset());

    if let Some(at) = self.movable.iter().position(|movable| *movable == handle) {
      self.movable.swap_remove(at);
    }

    Some(object)
  }
}
