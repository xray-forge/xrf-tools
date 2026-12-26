use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sysinfo::{MemoryRefreshKind, ProcessRefreshKind, ProcessesToUpdate, System};
use xrf_editor_core::TauriResult;

/// Shared reader of the machine's processes and memory, refreshed before every reading.
pub struct MachineProbeState {
  /// Opened by the first reading, so a failure fails that reading rather than the application's start, and the next one
  /// tries again.
  system: Arc<Mutex<Option<System>>>,
}

impl Default for MachineProbeState {
  fn default() -> Self {
    Self::new()
  }
}

impl MachineProbeState {
  /// Creates a reader that is not opened yet.
  pub fn new() -> Self {
    Self {
      system: Arc::new(Mutex::new(None)),
    }
  }

  /// Refreshes the processes and memory and passes the reader to `read`, on a blocking thread because the refresh walks
  /// every process of the machine.
  ///
  /// # Errors
  ///
  /// Returns an error when the machine cannot be read, or the blocking thread fails.
  pub async fn read<T: Send + 'static>(&self, read: impl FnOnce(&System) -> T + Send + 'static) -> TauriResult<T> {
    let system: Arc<Mutex<Option<System>>> = Arc::clone(&self.system);

    tauri::async_runtime::spawn_blocking(move || -> TauriResult<T> {
      let mut reader: MutexGuard<'_, Option<System>> = Self::lock(&system);
      let system: &mut System = Self::open(&mut reader)?;

      system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory(),
      );
      system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

      Ok(read(system))
    })
    .await
    .map_err(|error| format!("The machine could not be read: {error}"))?
  }

  /// Returns the reader, opening it on first use.
  fn open(reader: &mut Option<System>) -> TauriResult<&mut System> {
    match reader {
      Some(system) => Ok(system),
      empty => Ok(empty.insert(System::new().map_err(|error| format!("The machine could not be read: {error}"))?)),
    }
  }

  // Ignores poison: every reading first refreshes the whole reader, so one left half refreshed is repaired.
  fn lock(system: &Mutex<Option<System>>) -> MutexGuard<'_, Option<System>> {
    system.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
