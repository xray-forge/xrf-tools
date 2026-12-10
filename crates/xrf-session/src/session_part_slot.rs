use std::any::Any;
use std::sync::Arc;

use xrf_vfs::XrayInputRecord;

use crate::session_part::SessionPart;
use crate::session_part_cell::SessionPartCell;

/// One part's cell, its type erased, and its recorded inputs.
#[derive(Clone)]
pub(crate) struct SessionPartSlot {
  cell: Arc<dyn Any + Send + Sync>,
  pub(crate) inputs: XrayInputRecord,
  /// Part's [`SessionPart::NAME`], used by reports and change events.
  pub(crate) name: &'static str,
  /// Returns whether the cell holds a value.
  is_built: fn(&Self) -> bool,
  /// Returns the slot the next snapshot keeps, or `None` while the cell is empty.
  to_detached: fn(&Self) -> Option<Self>,
}

impl SessionPartSlot {
  /// Creates the slot of part `K`, read from `inputs`.
  pub(crate) fn new<K: SessionPart>(cell: SessionPartCell<K::Value>, inputs: XrayInputRecord) -> Self {
    Self {
      cell: Arc::new(cell),
      inputs,
      name: K::NAME,
      is_built: |slot| slot.get_cell::<K>().get().is_some(),
      to_detached: Self::to_detached_as::<K>,
    }
  }

  /// Returns the cell of part `K`, whose slot this is.
  pub(crate) fn get_cell<K: SessionPart>(&self) -> &SessionPartCell<K::Value> {
    self
      .cell
      .downcast_ref()
      .unwrap_or_else(|| unreachable!("a part's cell is filed under its own key"))
  }

  pub(crate) fn is_built(&self) -> bool {
    (self.is_built)(self)
  }

  /// Returns the slot the next snapshot keeps, with what [`SessionPart::to_detached`] hands it and an input record of its
  /// own, or `None` while the part is not built.
  pub(crate) fn to_detached(&self) -> Option<Self> {
    (self.to_detached)(self)
  }

  fn to_detached_as<K: SessionPart>(&self) -> Option<Self> {
    // The value before its inputs: a read files its inputs first, so the copy names every input of the value it is kept
    // with, whatever a reader still on the old snapshot adds meanwhile.
    let value: K::Value = K::to_detached(self.get_cell::<K>().get()?);

    Some(Self::new::<K>(SessionPartCell::of(value), self.inputs.to_detached()))
  }
}
