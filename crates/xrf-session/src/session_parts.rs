use std::any::TypeId;
use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_vfs::{XrayInputRecord, XraySearch, XrayVfs};

use crate::session_carried_parts::SessionCarriedParts;
#[cfg(any(test, feature = "fixtures"))]
use crate::session_declared_read::SessionDeclaredRead;
use crate::session_part::SessionPart;
use crate::session_part_cell::SessionPartCell;
use crate::session_part_id::SessionPartId;
use crate::session_part_reader::SessionPartReader;
#[cfg(any(test, feature = "fixtures"))]
use crate::session_part_request::SessionPartRequest;
use crate::session_part_slot::SessionPartSlot;
use crate::session_part_state::SessionPartState;

/// Parts a snapshot keeps, each built on first request and kept with the inputs its build read. A transient part
/// ([`SessionPart::IS_TRANSIENT`]) is kept only while a reader naming it runs.
///
/// Tests check that each build, and each read declared through [`Self::read_declared`], reads only the parts it names
/// as dependencies ([`SessionPart::DEPENDENCIES`]): this crate's own, and a host's through the `fixtures` feature. The
/// check knows the reader by the record its search adds to. Other builds check nothing.
pub struct SessionParts {
  slots: Mutex<HashMap<TypeId, SessionPartSlot>>,
  /// How many readers naming each transient part run. Locked before the slots where both are, as its last reader
  /// releases the part.
  readers: Mutex<HashMap<TypeId, u32>>,
  /// The declared reads under way, checked as builds are. One that panicked stays, its record named by no search again.
  #[cfg(any(test, feature = "fixtures"))]
  reads: Mutex<Vec<SessionDeclaredRead>>,
  /// Each part a declared read asked for, until a test takes them.
  #[cfg(any(test, feature = "fixtures"))]
  requested: Mutex<Vec<SessionPartRequest>>,
}

impl SessionParts {
  /// Creates an empty store.
  pub fn new() -> Self {
    Self::of(HashMap::new())
  }

  fn of(slots: HashMap<TypeId, SessionPartSlot>) -> Self {
    Self {
      slots: Mutex::new(slots),
      readers: Mutex::new(HashMap::new()),
      #[cfg(any(test, feature = "fixtures"))]
      reads: Mutex::new(Vec::new()),
      #[cfg(any(test, feature = "fixtures"))]
      requested: Mutex::new(Vec::new()),
    }
  }

  /// Returns the store with `value` already kept as part `K`, read from `inputs`.
  pub fn with<K: SessionPart>(self, value: K::Value, inputs: XrayInputRecord) -> Self {
    self
      .lock()
      .entry(TypeId::of::<K>())
      .or_insert_with(|| SessionPartSlot::new::<K>(SessionPartCell::of(value), inputs));

    self
  }

  /// Returns the store for the next snapshot over `vfs`, with every built part whose inputs are still current, and the
  /// parts not carried. A released part is carried released. A part building for the first time is not carried and is
  /// named, so its waiters ask again.
  pub fn to_current(&self, vfs: &XrayVfs) -> SessionCarriedParts {
    let mut carried: HashMap<TypeId, SessionPartSlot> = HashMap::new();
    let mut stale: Vec<&'static str> = Vec::new();
    // Copied out first, so no reader of the old snapshot waits while the inputs are checked.
    let slots: Vec<(TypeId, SessionPartSlot)> = self.lock().iter().map(|(key, slot)| (*key, slot.clone())).collect();

    for (key, slot) in slots {
      match slot.to_detached() {
        Some(detached) if detached.inputs.is_current_in(vfs) => {
          carried.insert(key, detached);
        }
        _ => stale.push(slot.id.get_name()),
      }
    }

    stale.sort_unstable();

    SessionCarriedParts {
      parts: Self::of(carried),
      stale,
    }
  }

  /// Returns the sorted names of built parts, released ones among them, which go stale when their value is derived
  /// again.
  pub fn list_built(&self) -> Vec<&'static str> {
    let mut built: Vec<&'static str> = self
      .lock()
      .values()
      .filter(|slot| slot.get_state() != SessionPartState::Unbuilt)
      .map(|slot| slot.id.get_name())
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
    self.get_slot::<K>().get_cell::<K>().get_or_init(build)
  }

  /// Returns part `K`, built by `build` on first request through a search that records its reads as the part's inputs.
  ///
  /// # Panics
  ///
  /// Panics when `build` panics, leaving the part unbuilt, and in a test where `search` reads for a build or a declared
  /// read that does not name `K` among its dependencies.
  pub fn get_or_record<K: SessionPart>(
    &self,
    search: &XraySearch,
    build: impl FnOnce(&XraySearch) -> K::Value + Send,
  ) -> K::Value {
    #[cfg(any(test, feature = "fixtures"))]
    self.check_dependency(search, SessionPartId::of::<K>());

    let slot: SessionPartSlot = self.get_slot::<K>();
    let value: K::Value = slot.get_cell::<K>().get_or_init(|| {
      let _reader: SessionPartReader<'_> = self.start_reading(K::DEPENDENCIES);

      build(&search.clone().with_recording(&slot.inputs))
    });

    search.record_inputs(&slot.inputs);

    value
  }

  /// Runs `read` through a search recording into part `K`'s inputs, for parts read one key at a time after building.
  /// The inputs also join the caller's when `search` records.
  ///
  /// # Panics
  ///
  /// Panics in a test where `search` reads for a build or a declared read that does not name `K` among its
  /// dependencies.
  pub fn record<K: SessionPart, T>(&self, search: &XraySearch, read: impl FnOnce(&XraySearch) -> T) -> T {
    #[cfg(any(test, feature = "fixtures"))]
    self.check_dependency(search, SessionPartId::of::<K>());

    let inputs: XrayInputRecord = self.get_slot::<K>().inputs;
    let read: T = {
      let _reader: SessionPartReader<'_> = self.start_reading(K::DEPENDENCIES);

      read(&search.clone().with_recording(&inputs))
    };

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

  /// Drops part `K`'s value and keeps its inputs, so the part still counts as built: later snapshots carry it while its
  /// inputs stay current, and it goes stale with them. The next request builds it again. A reader holding the value
  /// keeps it. Does nothing for a part not requested, still building or already released.
  pub fn release<K: SessionPart>(&self) {
    // Dropped here, the store unlocked, as freeing a large value takes a while.
    drop(self.take_released(TypeId::of::<K>()));
  }

  /// Runs `read` as a reader named `reader` that reads only the parts `dependencies` names, as a part's build reads its
  /// own: a test hands `read` a search that panics where it reads another part. Other builds, and a `search` that
  /// already records, hand `read` the search as it is.
  pub fn read_declared<T>(
    &self,
    reader: &'static str,
    dependencies: &'static [SessionPartId],
    search: &XraySearch,
    read: impl FnOnce(&XraySearch) -> T,
  ) -> T {
    let _reader: SessionPartReader<'_> = self.start_reading(dependencies);

    #[cfg(any(test, feature = "fixtures"))]
    if search.get_record().is_none() {
      let record: XrayInputRecord = XrayInputRecord::new();

      self.lock_reads().push(SessionDeclaredRead {
        record: record.clone(),
        name: reader,
        dependencies,
      });

      let value: T = read(&search.clone().with_recording(&record));

      self.lock_reads().retain(|declared| !declared.record.ptr_eq(&record));

      return value;
    }

    let _ = (reader, dependencies);

    read(search)
  }

  /// Whether `part`'s value is held, without building or cloning it.
  pub fn is_held(&self, part: SessionPartId) -> bool {
    self
      .lock()
      .get(&part.get_type_id())
      .is_some_and(|slot| slot.get_state() == SessionPartState::Built)
  }

  /// Returns part `K` if its value is held, without building it.
  pub fn get<K: SessionPart>(&self) -> Option<K::Value> {
    self.find_slot::<K>()?.get_cell::<K>().get().cloned()
  }

  /// Returns the inputs part `K` was built from, if requested.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn get_inputs<K: SessionPart>(&self) -> Option<XrayInputRecord> {
    self.find_slot::<K>().map(|slot| slot.inputs)
  }

  /// Returns every requested part by key type name, with its inputs.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn list_inputs(&self) -> Vec<(&'static str, XrayInputRecord)> {
    self
      .lock()
      .values()
      .map(|slot| (slot.id.get_name(), slot.inputs.clone()))
      .collect()
  }

  fn get_slot<K: SessionPart>(&self) -> SessionPartSlot {
    self
      .lock()
      .entry(TypeId::of::<K>())
      .or_insert_with(|| SessionPartSlot::new::<K>(SessionPartCell::new::<K>(), XrayInputRecord::new()))
      .clone()
  }

  fn find_slot<K: SessionPart>(&self) -> Option<SessionPartSlot> {
    self.lock().get(&TypeId::of::<K>()).cloned()
  }

  /// Counts a reader naming `dependencies` as running until the returned guard drops.
  fn start_reading(&self, dependencies: &'static [SessionPartId]) -> SessionPartReader<'_> {
    if dependencies.iter().any(|part| part.is_transient()) {
      let mut readers: MutexGuard<'_, HashMap<TypeId, u32>> = self.lock_readers();

      for part in dependencies.iter().filter(|part| part.is_transient()) {
        *readers.entry(part.get_type_id()).or_default() += 1;
      }
    }

    SessionPartReader {
      parts: self,
      dependencies,
    }
  }

  /// Counts a reader naming `dependencies` as ended, releasing each transient part it was the last running reader of.
  pub(crate) fn end_reading(&self, dependencies: &'static [SessionPartId]) {
    if !dependencies.iter().any(|part| part.is_transient()) {
      return;
    }

    let mut released: Vec<SessionPartSlot> = Vec::new();
    let mut readers: MutexGuard<'_, HashMap<TypeId, u32>> = self.lock_readers();

    for part in dependencies.iter().filter(|part| part.is_transient()) {
      let key: TypeId = part.get_type_id();
      let count: &mut u32 = readers.entry(key).or_default();

      *count = count.saturating_sub(1);

      if *count == 0 {
        readers.remove(&key);
        released.extend(self.take_released(key));
      }
    }

    drop(readers);
    // Dropped here, the store unlocked, as freeing a large value takes a while.
    drop(released);
  }

  /// Replaces the built slot of the part keyed `key` with its released one, returning the slot it held.
  fn take_released(&self, key: TypeId) -> Option<SessionPartSlot> {
    self
      .lock()
      .get_mut(&key)
      .filter(|slot| slot.get_state() == SessionPartState::Built)
      .map(|slot| {
        let next: SessionPartSlot = slot.to_released();

        std::mem::replace(slot, next)
      })
  }

  /// Panics where `search` reads for a part's build or a declared read that does not name `part` among its
  /// dependencies; a part may read itself, as one recorded a key at a time does.
  #[cfg(any(test, feature = "fixtures"))]
  fn check_dependency(&self, search: &XraySearch, part: SessionPartId) {
    let Some(record) = search.get_record() else {
      return;
    };
    let building: Option<SessionPartId> = self
      .lock()
      .values()
      .find(|slot| slot.inputs.ptr_eq(record))
      .map(|slot| slot.id);

    if let Some(reader) = building {
      assert!(
        reader == part || reader.get_dependencies().contains(&part),
        "The part '{}' reads the part '{}' without naming it among its dependencies",
        reader.get_name(),
        part.get_name()
      );

      return;
    }

    let reads: MutexGuard<'_, Vec<SessionDeclaredRead>> = self.lock_reads();

    if let Some(read) = reads.iter().find(|read| read.record.ptr_eq(record)) {
      assert!(
        read.dependencies.contains(&part),
        "The read '{}' reads the part '{}' without naming it among its dependencies",
        read.name,
        part.get_name()
      );

      self
        .requested
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(SessionPartRequest {
          reader: read.name,
          part,
        });
    }
  }

  /// Takes the parts declared reads asked for since the last take, so a test can show a read reaches every part it
  /// names.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn take_requested(&self) -> Vec<SessionPartRequest> {
    std::mem::take(&mut *self.requested.lock().unwrap_or_else(PoisonError::into_inner))
  }

  /// Locks the declared reads, ignoring poisoning since each is only pushed or removed whole.
  #[cfg(any(test, feature = "fixtures"))]
  fn lock_reads(&self) -> MutexGuard<'_, Vec<SessionDeclaredRead>> {
    self.reads.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Locks the running readers' counts, ignoring poisoning since each count changes in one step.
  fn lock_readers(&self) -> MutexGuard<'_, HashMap<TypeId, u32>> {
    self.readers.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Locks the slots, ignoring poisoning since slots are only added and replaced whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<TypeId, SessionPartSlot>> {
    self.slots.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Default for SessionParts {
  fn default() -> Self {
    Self::new()
  }
}

impl fmt::Debug for SessionParts {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let names: Vec<&'static str> = self.lock().values().map(|slot| slot.id.get_name()).collect();

    formatter.debug_struct("SessionParts").field("parts", &names).finish()
  }
}
