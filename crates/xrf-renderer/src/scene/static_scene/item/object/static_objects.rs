use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderModel, RenderObject, StaticModelMobility};
use xrf_renderer_core::{ProxyHandle, ProxyStore};

use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;

/// Spawned objects of a static scene by handle, object index or place, with the movable ones listed apart.
#[derive(Default)]
pub(crate) struct StaticObjects {
  store: ProxyStore<StaticObjectProxy, RenderObject>,
  by_object: HashMap<u32, ProxyHandle<RenderObject>>,
  by_place: HashMap<u32, ProxyHandle<RenderObject>>,
  movable: Vec<ProxyHandle<RenderObject>>,
}

impl StaticObjects {
  pub(crate) fn get(&self, handle: ProxyHandle<RenderObject>) -> Option<&StaticObjectProxy> {
    self.store.get(handle)
  }

  pub(crate) fn get_mut(&mut self, handle: ProxyHandle<RenderObject>) -> Option<&mut StaticObjectProxy> {
    self.store.get_mut(handle)
  }

  /// Returns the object with a spawned object index, if it is in the scene.
  pub(crate) fn find(&self, object: u32) -> Option<&StaticObjectProxy> {
    self.store.get(*self.by_object.get(&object)?)
  }

  /// Returns the object at a place, if there is one.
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

  pub(crate) fn iter(&self) -> impl Iterator<Item = (ProxyHandle<RenderObject>, &StaticObjectProxy)> {
    self.store.iter()
  }

  /// Returns the movable objects.
  pub(crate) fn list_movable(&self) -> impl Iterator<Item = (ProxyHandle<RenderObject>, &StaticObjectProxy)> {
    self
      .movable
      .iter()
      .filter_map(|handle| Some((*handle, self.store.get(*handle)?)))
  }

  /// Returns the number of movable objects.
  pub(crate) fn get_movable_count(&self) -> usize {
    self.movable.len()
  }

  /// Returns the objects that use a model.
  pub(crate) fn list_standing(&self, model: ProxyHandle<RenderModel>) -> Vec<ProxyHandle<RenderObject>> {
    self
      .store
      .iter()
      .filter(|(_, object)| object.model == model)
      .map(|(handle, _)| handle)
      .collect()
  }

  /// Returns whether the handle's slot is already taken, so `insert` would refuse it.
  pub(crate) fn is_held(&self, handle: ProxyHandle<RenderObject>) -> bool {
    self.store.is_held(handle)
  }

  /// Inserts an object at its handle, and returns the earlier object with the same index, which it replaces.
  pub(crate) fn insert(
    &mut self,
    handle: ProxyHandle<RenderObject>,
    object: StaticObjectProxy,
  ) -> Option<ProxyHandle<RenderObject>> {
    let (index, place): (u32, u32) = (object.object, object.place.get_offset());

    if object.mobility == StaticModelMobility::Movable {
      self.movable.push(handle);
    }

    self.store.insert(handle, object);
    self.by_place.insert(place, handle);

    self.by_object.insert(index, handle)
  }

  /// Removes and returns an object, or `None` if it is already gone.
  pub(crate) fn remove(&mut self, handle: ProxyHandle<RenderObject>) -> Option<StaticObjectProxy> {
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
