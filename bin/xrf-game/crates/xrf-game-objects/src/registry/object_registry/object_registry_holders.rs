use std::slice::Iter;

use crate::id::object_id::ObjectId;
use crate::registry::object_registry::ObjectRegistry;
use crate::registry::object_transfer::ObjectTransfer;

impl ObjectRegistry {
  /// Returns the holder of `id`; `None` when unheld or unknown.
  pub fn get_parent(&self, id: ObjectId) -> Option<ObjectId> {
    self.parents.get(id).copied()
  }

  /// Returns the objects `id` holds, in insertion order.
  pub fn get_children(&self, id: ObjectId) -> &[ObjectId] {
    self.children.get(id).map_or(&[], Vec::as_slice)
  }

  /// Returns the objects `id` carries: those it holds, each followed by what it carries itself, in insertion order.
  pub fn iter_carried(&self, id: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    let mut current: Iter<'_, ObjectId> = self.get_children(id).iter();
    // The rest of each level above. It stays empty, and so unallocated, where nothing held holds anything.
    let mut outer: Vec<Iter<'_, ObjectId>> = Vec::new();

    std::iter::from_fn(move || {
      loop {
        let Some(next) = current.next() else {
          current = outer.pop()?;

          continue;
        };
        let children: &[ObjectId] = self.get_children(*next);

        if !children.is_empty() {
          outer.push(std::mem::replace(&mut current, children.iter()));
        }

        return Some(*next);
      }
    })
  }

  /// Returns whether `holder` holds `id`, or holds something that carries it.
  pub fn is_carrying(&self, holder: ObjectId, id: ObjectId) -> bool {
    holder != id && self.is_holding(holder, id)
  }

  /// Returns who carries `id`: the holder of the outermost object it is in, or `None` when unheld or unknown.
  pub fn find_carrier(&self, id: ObjectId) -> Option<ObjectId> {
    std::iter::successors(self.get_parent(id), |holder| self.get_parent(*holder)).last()
  }

  /// Returns the stamp of the holder relation ([`IdMap::get_stamp`]), which advances whenever a holder's contents
  /// change.
  pub fn get_children_stamp(&self) -> u64 {
    self.children.get_stamp()
  }

  /// Puts `id` last under `parent`, or under nothing, without switching it online or offline.
  ///
  /// Returns `false`, changing nothing, when either is unknown or `id` is or holds `parent`. A change in play goes
  /// through [`Self::transfer`].
  pub(crate) fn set_parent(&mut self, id: ObjectId, parent: Option<ObjectId>) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    if let Some(parent) = parent
      && (!self.records.contains(parent) || self.is_holding(id, parent))
    {
      return false;
    }

    let from: Option<ObjectId> = self.find_carrier(id);
    let to: Option<ObjectId> = parent.map(|parent| self.find_carrier(parent).unwrap_or(parent));
    let previous: Option<ObjectId> = self.parents.remove(id);

    if previous != parent {
      self.tell_transfer(id, from, to);
    }

    if let Some(previous) = previous
      && let Some(children) = self.children.get_mut(previous)
    {
      children.retain(|child| *child != id);

      if children.is_empty() {
        self.children.remove(previous);
      }
    }

    if let Some(parent) = parent {
      self.parents.insert(id, parent);

      match self.children.get_mut(parent) {
        Some(children) => children.push(id),
        None => {
          self.children.insert(parent, vec![id]);
        }
      }
    }

    true
  }

  /// Transfers `id` to `holder` at `tick`, as A-Life's ownership events do (`GE_OWNERSHIP_TAKE`,
  /// `GE_OWNERSHIP_REJECT`).
  ///
  /// The object goes last under the holder and switches online or offline with it, along with everything it holds.
  /// Without a holder it keeps its switching and its own recorded place, which the holder's moves never updated, so a
  /// drop must place it.
  ///
  /// Returns `false`, changing nothing, when either is unknown or `id` is or holds `holder`.
  pub fn transfer(&mut self, id: ObjectId, holder: Option<ObjectId>, tick: u64) -> bool {
    if !self.set_parent(id, holder) {
      return false;
    }

    match holder {
      Some(holder) if self.is_online(holder) => {
        self.bring_online(id, tick);
      }
      Some(_) => {
        self.take_offline(id);
      }
      None => {}
    }

    true
  }

  /// Returns whether `holder` is `id` or holds it at any depth.
  pub(super) fn is_holding(&self, holder: ObjectId, id: ObjectId) -> bool {
    let mut current: Option<ObjectId> = Some(id);

    while let Some(id) = current {
      if id == holder {
        return true;
      }

      current = self.parents.get(id).copied();
    }

    false
  }

  /// Tells the lifecycle that `id`, and with it all it carries, went from the carrier `from` to `to`.
  pub(super) fn tell_transfer(&mut self, id: ObjectId, from: Option<ObjectId>, to: Option<ObjectId>) {
    let moved: Vec<ObjectId> = std::iter::once(id).chain(self.iter_carried(id)).collect();

    for object in moved {
      if let Some(record) = self.records.get(object) {
        self.lifecycle.add_transfer(ObjectTransfer {
          object,
          entity: record.entity.clone(),
          from,
          to,
        });
      }
    }
  }
}
