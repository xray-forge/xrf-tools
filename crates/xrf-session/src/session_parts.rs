use std::any::{Any, TypeId};
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use xrf_collections::HashMap;
use xrf_job::PoolOnceLock;
use xrf_vfs::{XrayInputRecord, XraySearch, XrayVfs};

use crate::session_part::SessionPart;

/// Parts a snapshot keeps, each built on first request and kept with the inputs its build read.
pub struct SessionParts {
  slots: Mutex<HashMap<TypeId, SessionPartSlot>>,
}

/// One part's cell and its recorded inputs.
#[derive(Clone)]
struct SessionPartSlot {
  cell: Arc<dyn Any + Send + Sync>,
  inputs: XrayInputRecord,
  /// Part's [`SessionPart::NAME`], used by reports and change events.
  name: &'static str,
  /// Returns whether the type-erased cell holds a value.
  is_built: fn(&(dyn Any + Send + Sync)) -> bool,
  /// Returns the type-erased cell the next snapshot keeps, or `None` while this one is empty.
  to_detached: fn(&(dyn Any + Send + Sync)) -> Option<Arc<dyn Any + Send + Sync>>,
}

/// Part value, empty until built.
enum SessionPartCell<V> {
  Plain(OnceLock<V>),
  Pooled(PoolOnceLock<V>),
}

impl SessionParts {
  /// Creates an empty store.
  pub fn new() -> Self {
    Self {
      slots: Mutex::new(HashMap::new()),
    }
  }

  /// Returns the store with `value` already kept as part `K`, read from `inputs`.
  pub fn with<K: SessionPart>(self, value: K::Value, inputs: XrayInputRecord) -> Self {
    // A kept part is never built, so even a pooled one takes a plain cell rather than a thread to fill it on.
    self.lock().entry(TypeId::of::<K>()).or_insert_with(|| SessionPartSlot {
      cell: Arc::new(SessionPartCell::Plain(OnceLock::from(value))),
      inputs,
      name: K::NAME,
      is_built: SessionPartCell::<K::Value>::is_built_erased,
      to_detached: SessionPartCell::<K::Value>::to_detached_erased::<K>,
    });

    self
  }

  /// Returns the store for the next snapshot over `vfs`, with every built part whose inputs are still current, plus the
  /// sorted names of parts not carried. A part still building is not carried and is named, so its waiters ask again.
  pub fn to_current(&self, vfs: &XrayVfs) -> (Self, Vec<&'static str>) {
    let mut carried: HashMap<TypeId, SessionPartSlot> = HashMap::new();
    let mut stale: Vec<&'static str> = Vec::new();
    // Copied out first, so no reader of the old snapshot waits while the inputs are checked.
    let slots: Vec<(TypeId, SessionPartSlot)> = self.lock().iter().map(|(key, slot)| (*key, slot.clone())).collect();

    for (key, slot) in slots {
      // The value before its inputs: a read files its inputs first, so the copy names every input of the value it is kept
      // with, whatever a reader still on the old snapshot adds meanwhile.
      let cell: Option<Arc<dyn Any + Send + Sync>> = (slot.to_detached)(slot.cell.as_ref());
      let inputs: XrayInputRecord = slot.inputs.to_detached();

      match cell {
        Some(cell) if inputs.is_current_in(vfs) => {
          carried.insert(key, SessionPartSlot { cell, inputs, ..slot });
        }
        _ => stale.push(slot.name),
      }
    }

    stale.sort_unstable();

    (
      Self {
        slots: Mutex::new(carried),
      },
      stale,
    )
  }

  /// Returns the sorted names of built parts, which go stale when their value is derived again.
  pub fn list_built(&self) -> Vec<&'static str> {
    let mut built: Vec<&'static str> = self
      .lock()
      .values()
      .filter(|slot| (slot.is_built)(slot.cell.as_ref()))
      .map(|slot| slot.name)
      .collect();

    built.sort_unstable();
    built
  }

  /// Returns part `K`, built by `build` on first request, for a part that reads nothing of the project.
  ///
  /// # Panics
  ///
  /// Panics when `build` panics, leaving the part unbuilt.
  pub fn get_or_init<K: SessionPart>(&self, build: impl FnOnce() -> K::Value + Send) -> K::Value {
    self.get_slot::<K>().0.get_or_init(build)
  }

  /// Returns part `K`, built by `build` on first request through a search that records its reads as the part's inputs.
  ///
  /// # Panics
  ///
  /// Panics when `build` panics, leaving the part unbuilt.
  pub fn get_or_record<K: SessionPart>(
    &self,
    search: &XraySearch,
    build: impl FnOnce(&XraySearch) -> K::Value + Send,
  ) -> K::Value {
    let (cell, inputs) = self.get_slot::<K>();
    let value: K::Value = cell.get_or_init(|| build(&search.clone().with_recording(&inputs)));

    search.record_inputs(&inputs);

    value
  }

  /// Runs `read` through a search recording into part `K`'s inputs, for parts read one key at a time after building.
  /// The inputs also join the caller's when `search` records.
  pub fn record<K: SessionPart, T>(&self, search: &XraySearch, read: impl FnOnce(&XraySearch) -> T) -> T {
    let inputs: XrayInputRecord = self.get_slot::<K>().1;
    let read: T = read(&search.clone().with_recording(&inputs));

    search.record_inputs(&inputs);

    read
  }

  /// Runs `read` through a search recording into the inputs of part `K`, which keeps only those inputs, so commits to
  /// them mark it stale. The part counts as built from the first read and is never pooled.
  pub fn record_read<K: SessionPart<Value = ()>, T>(
    &self,
    search: &XraySearch,
    read: impl FnOnce(&XraySearch) -> T,
  ) -> T {
    self.get_or_init::<K>(|| ());

    self.record::<K, T>(search, read)
  }

  /// Returns part `K` if already built, without building it.
  pub fn get<K: SessionPart>(&self) -> Option<K::Value> {
    self.find_slot::<K>()?.0.get()
  }

  /// Returns the inputs part `K` was built from, if requested.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn get_inputs<K: SessionPart>(&self) -> Option<XrayInputRecord> {
    self.find_slot::<K>().map(|(_, inputs)| inputs)
  }

  /// Returns every requested part by key type name, with its inputs.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn list_inputs(&self) -> Vec<(&'static str, XrayInputRecord)> {
    self
      .lock()
      .values()
      .map(|slot| (slot.name, slot.inputs.clone()))
      .collect()
  }

  fn get_slot<K: SessionPart>(&self) -> (Arc<SessionPartCell<K::Value>>, XrayInputRecord) {
    let slot: SessionPartSlot = self
      .lock()
      .entry(TypeId::of::<K>())
      .or_insert_with(|| SessionPartSlot {
        cell: Arc::new(if K::IS_POOLED {
          SessionPartCell::Pooled(PoolOnceLock::<K::Value>::new())
        } else {
          SessionPartCell::Plain(OnceLock::<K::Value>::new())
        }),
        inputs: XrayInputRecord::new(),
        name: K::NAME,
        is_built: SessionPartCell::<K::Value>::is_built_erased,
        to_detached: SessionPartCell::<K::Value>::to_detached_erased::<K>,
      })
      .clone();

    Self::downcast::<K>(slot)
  }

  fn find_slot<K: SessionPart>(&self) -> Option<(Arc<SessionPartCell<K::Value>>, XrayInputRecord)> {
    let slot: SessionPartSlot = self.lock().get(&TypeId::of::<K>())?.clone();

    Some(Self::downcast::<K>(slot))
  }

  fn downcast<K: SessionPart>(slot: SessionPartSlot) -> (Arc<SessionPartCell<K::Value>>, XrayInputRecord) {
    let cell: Arc<SessionPartCell<K::Value>> = slot
      .cell
      .downcast::<SessionPartCell<K::Value>>()
      .unwrap_or_else(|_| unreachable!("a part's cell is filed under its own key"));

    (cell, slot.inputs)
  }

  /// Locks the slots, ignoring poisoning since slots are only added whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<TypeId, SessionPartSlot>> {
    self.slots.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl<V: Clone + Send> SessionPartCell<V> {
  fn get_or_init(&self, build: impl FnOnce() -> V + Send) -> V {
    match self {
      Self::Plain(cell) => cell.get_or_init(build).clone(),
      Self::Pooled(cell) => cell.get_or_init(build).clone(),
    }
  }

  fn get(&self) -> Option<V> {
    match self {
      Self::Plain(cell) => cell.get().cloned(),
      Self::Pooled(cell) => cell.get().cloned(),
    }
  }
}

impl<V: Send + Sync + 'static> SessionPartCell<V> {
  /// Returns whether `cell`, a type-erased cell of this type, holds a value.
  fn is_built_erased(cell: &(dyn Any + Send + Sync)) -> bool {
    match cell.downcast_ref::<Self>() {
      Some(Self::Plain(cell)) => cell.get().is_some(),
      Some(Self::Pooled(cell)) => cell.get().is_some(),
      None => unreachable!("a part's cell is filed under its own key"),
    }
  }

  /// Returns a cell holding what part `K` hands the next snapshot of `cell`'s value, or `None` while `cell` is empty.
  fn to_detached_erased<K: SessionPart<Value = V>>(cell: &(dyn Any + Send + Sync)) -> Option<Arc<dyn Any + Send + Sync>>
  where
    V: Clone,
  {
    let Some(cell) = cell.downcast_ref::<Self>() else {
      unreachable!("a part's cell is filed under its own key");
    };
    let value: V = K::to_detached(&cell.get()?);

    Some(Arc::new(Self::Plain(OnceLock::from(value))))
  }
}

impl Default for SessionParts {
  fn default() -> Self {
    Self::new()
  }
}

impl fmt::Debug for SessionParts {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let names: Vec<&'static str> = self.lock().values().map(|slot| slot.name).collect();

    formatter.debug_struct("SessionParts").field("parts", &names).finish()
  }
}
