use std::any::Any;
use std::sync::Arc;

use xrf_vfs::XrayInputRecord;

use crate::session_part::SessionPart;
use crate::session_part_cell::SessionPartCell;
use crate::session_part_id::SessionPartId;
use crate::session_part_state::SessionPartState;

/// Type-erased cell of one part, with its recorded inputs.
#[derive(Clone)]
pub(crate) struct SessionPartSlot {
  cell: Arc<dyn Any + Send + Sync>,
  pub(crate) inputs: XrayInputRecord,
  /// Id of the part held.
  pub(crate) id: SessionPartId,
  /// Returns the cell's state.
  get_state: fn(&Self) -> SessionPartState,
  /// Returns the slot the next snapshot keeps, or `None` for a part not built.
  to_detached: fn(&Self) -> Option<Self>,
  /// Returns the slot kept after the value is dropped.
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

  /// Returns the cell, which must be of part `K`.
  pub(crate) fn get_cell<K: SessionPart>(&self) -> &SessionPartCell<K::Value> {
    self
      .cell
      .downcast_ref()
      .unwrap_or_else(|| unreachable!("a part's cell is filed under its own key"))
  }

  pub(crate) fn get_state(&self) -> SessionPartState {
    (self.get_state)(self)
  }

  /// Returns the slot kept after the value is dropped: an empty cell and the same inputs.
  pub(crate) fn to_released(&self) -> Self {
    (self.to_released)(self)
  }

  /// Returns the slot for the next snapshot, or `None` while the part is not built.
  ///
  /// It holds the value from [`SessionPart::to_detached`], or none if released, and its own copy of the inputs.
  pub(crate) fn to_detached(&self) -> Option<Self> {
    (self.to_detached)(self)
  }

  fn to_detached_as<K: SessionPart>(&self) -> Option<Self> {
    // The value is copied before its inputs: a read records its inputs first, so the copy holds every input of the
    // value even while a reader of the old snapshot adds more.
    let cell: SessionPartCell<K::Value> = match self.get_cell::<K>().get() {
      Some(value) => SessionPartCell::of(K::to_detached(value)),
      None if self.get_state() == SessionPartState::Released => SessionPartCell::released::<K>(),
      None => return None,
    };

    Some(Self::new::<K>(cell, self.inputs.to_detached()))
  }
}
