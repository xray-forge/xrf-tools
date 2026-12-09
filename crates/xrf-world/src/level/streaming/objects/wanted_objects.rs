use std::slice::{Iter, IterMut};
use std::vec::Drain;

use xrf_renderer::StaticObjectProxy;
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::wanted_object::WantedObject;

/// Objects an origin wants, keys ascending, each found by its key.
#[derive(Debug, Default)]
pub(crate) struct WantedObjects {
  objects: Vec<WantedObject>,
}

impl WantedObjects {
  /// Wants an object whose key is above every one wanted.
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

  /// The object at `index` in the order of the keys.
  pub(crate) fn get_mut(&mut self, index: usize) -> Option<&mut WantedObject> {
    self.objects.get_mut(index)
  }

  pub(crate) fn find(&self, key: WorldObjectKey) -> Option<&WantedObject> {
    self.find_index(key).map(|index| &self.objects[index])
  }

  pub(crate) fn find_mut(&mut self, key: WorldObjectKey) -> Option<&mut WantedObject> {
    self.find_index(key).map(|index| &mut self.objects[index])
  }

  /// The scene handle of the object at `key` while it stands.
  pub(crate) fn find_standing(&self, key: WorldObjectKey) -> Option<ProxyHandle<StaticObjectProxy>> {
    self.find(key)?.standing
  }

  /// Whether the object at `index` hangs from one that does not stand.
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
