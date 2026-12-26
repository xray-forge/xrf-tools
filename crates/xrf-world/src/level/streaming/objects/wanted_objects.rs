use std::slice::{Iter, IterMut};
use std::vec::Drain;

use xrf_renderer_contract::RenderObject;
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::wanted_object::WantedObject;

/// Objects an origin wants, in ascending order of keys, with lookup by key.
#[derive(Debug, Default)]
pub(crate) struct WantedObjects {
  objects: Vec<WantedObject>,
}

impl WantedObjects {
  /// Adds an object whose key is above every other.
  pub(crate) fn push(&mut self, object: WantedObject) {
    self.objects.push(object);
  }

  pub(crate) fn clear(&mut self) {
    self.objects.clear();
  }

  pub(crate) fn drain(&mut self) -> Drain<'_, WantedObject> {
    self.objects.drain(..)
  }

  pub(crate) fn count(&self) -> usize {
    self.objects.len()
  }

  pub(crate) fn iter(&self) -> Iter<'_, WantedObject> {
    self.objects.iter()
  }

  pub(crate) fn iter_mut(&mut self) -> IterMut<'_, WantedObject> {
    self.objects.iter_mut()
  }

  /// Returns the object at `index` in key order.
  pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut WantedObject> {
    self.objects.get_mut(index)
  }

  pub(crate) fn find(&self, key: WorldObjectKey) -> Option<&WantedObject> {
    self.find_index(key).map(|index| &self.objects[index])
  }

  pub(crate) fn find_mut(&mut self, key: WorldObjectKey) -> Option<&mut WantedObject> {
    self.find_index(key).map(|index| &mut self.objects[index])
  }

  /// Returns the scene handle of the object at `key` while it is placed.
  pub(crate) fn find_standing(&self, key: WorldObjectKey) -> Option<ProxyHandle<RenderObject>> {
    self.find(key)?.standing
  }

  /// Returns whether the object at `index` is attached to one that is not placed.
  pub(crate) fn is_orphan(&self, index: usize) -> bool {
    self
      .objects
      .get(index)
      .and_then(|object| object.attachment.as_ref())
      .is_some_and(|attachment| self.find_standing(attachment.parent).is_none())
  }

  fn find_index(&self, key: WorldObjectKey) -> Option<usize> {
    self.objects.binary_search_by_key(&key, |object| object.key).ok()
  }
}

impl From<Vec<WantedObject>> for WantedObjects {
  fn from(mut objects: Vec<WantedObject>) -> Self {
    objects.sort_by_key(|object| object.key);

    Self { objects }
  }
}
