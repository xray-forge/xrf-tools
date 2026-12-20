use std::any::Any;
use std::sync::Arc;

use xrf_vfs::XrayInputRecord;

use crate::session_part::SessionPart;
use crate::session_part_cell::SessionPartCell;
use crate::session_part_id::SessionPartId;
use crate::session_part_state::SessionPartState;

/// One part's cell, its type erased, and its recorded inputs.
#[derive(Clone)]
pub(crate) struct SessionPartSlot {
  cell: Arc<dyn Any + Send + Sync>,
  pub(crate) inputs: XrayInputRecord,
  /// The part, whose name reports and change events use.
  pub(crate) id: SessionPartId,
  /// Returns the cell's state.
  get_state: fn(&Self) -> SessionPartState,
  /// Returns the slot the next snapshot keeps, or `None` for a part not built.
  to_detached: fn(&Self) -> Option<Self>,
  /// Returns the slot kept once the value is let go of.
  to_released: fn(&Self) -> Self,
}

impl SessionPartSlot {
  /// Creates the slot of part `K`, read from `inputs`.
  pub(crate) fn new<K: SessionPart>(cell: SessionPartCell<K::Value>, inputs: XrayInputRecord) -> Self {
    Self {
      cell: Arc::new(cell),
      inputs,
      id: SessionPartId::of::<K>(),
      get_state: |slot| slot.get_cell::<K>().get_state(),
      to_detached: Self::to_detached_as::<K>,
      to_released: |slot| Self::new::<K>(SessionPartCell::released::<K>(), slot.inputs.clone()),
    }
  }

  /// Returns the cell of part `K`, whose slot this is.
  pub(crate) fn get_cell<K: SessionPart>(&self) -> &SessionPartCell<K::Value> {
    self
      .cell
      .downcast_ref()
      .unwrap_or_else(|| unreachable!("a part's cell is filed under its own key"))
  }

  pub(crate) fn get_state(&self) -> SessionPartState {
    (self.get_state)(self)
  }

  /// Returns the slot the part keeps once its value is let go of: an empty cell to build in again, and the same inputs.
  pub(crate) fn to_released(&self) -> Self {
    (self.to_released)(self)
  }

  /// Returns the slot the next snapshot keeps, with what [`SessionPart::to_detached`] hands it, or released where this
  /// one is, and an input record of its own; `None` while the part is not built.
  pub(crate) fn to_detached(&self) -> Option<Self> {
    (self.to_detached)(self)
  }

  fn to_detached_as<K: SessionPart>(&self) -> Option<Self> {
    // The value before its inputs: a read files its inputs first, so the copy names every input of the value it is kept
    // with, whatever a reader still on the old snapshot adds meanwhile.
    let cell: SessionPartCell<K::Value> = match self.get_cell::<K>().get() {
      Some(value) => SessionPartCell::of(K::to_detached(value)),
      None if self.get_state() == SessionPartState::Released => SessionPartCell::released::<K>(),
      None => return None,
    };

    Some(Self::new::<K>(cell, self.inputs.to_detached()))
  }
}
