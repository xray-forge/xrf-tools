use std::thread;

use serde::Serialize;
use sysinfo::{MemoryRefreshKind, System};
use xrf_units::format_bytes;

/// Machine facts that stay the same while the application runs.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineInfo {
  /// Name of the operating system, such as `Windows` or `Ubuntu`.
  pub os_name: Option<String>,
  /// Version of the operating system.
  pub os_version: Option<String>,
  /// Kernel version, which on Windows is the build number.
  pub kernel_version: Option<String>,
  /// Architecture of the processor, which can differ from the application's build target.
  pub arch: String,
  /// Number of logical processors, which sizes the worker pool; zero when it cannot be read.
  pub cpu_count: u32,
  /// Number of physical cores; absent when the platform does not report it.
  pub physical_core_count: Option<u32>,
  /// Physical memory of the machine in bytes; zero when it cannot be read.
  pub total_memory: u64,
}

impl MachineInfo {
  /// Text of a fact the system does not tell.
  const UNKNOWN: &'static str = "unknown";

  /// Reads the machine's facts.
  pub fn read() -> Self {
    Self {
      os_name: System::name().ok(),
      os_version: System::os_version().ok(),
      kernel_version: System::kernel_version().ok(),
      arch: System::cpu_arch(),
      cpu_count: Self::count_logical_cpus(),
      physical_core_count: System::physical_core_count().ok().map(|it| it as u32),
      total_memory: Self::read_total_memory(),
    }
  }

  /// Formats the operating system, such as `Windows 11, kernel 26200`.
  pub fn format_system(&self) -> String {
    let system: String = [self.os_name.as_deref(), self.os_version.as_deref()]
      .into_iter()
      .flatten()
      .collect::<Vec<&str>>()
      .join(" ");

    format!(
      "{}, kernel {}",
      if system.is_empty() { Self::UNKNOWN } else { &system },
      self.kernel_version.as_deref().unwrap_or(Self::UNKNOWN)
    )
  }

  /// Formats the processor, such as `x86_64, 16 logical, 8 physical`.
  pub fn format_processors(&self) -> String {
    let physical: String = self
      .physical_core_count
      .map(|count| format!(", {count} physical"))
      .unwrap_or_default();

    format!("{}, {} logical{physical}", self.arch, self.cpu_count)
  }

  /// Formats the physical memory, such as `32 GB`.
  pub fn format_memory(&self) -> String {
    if self.total_memory == 0 {
      String::from(Self::UNKNOWN)
    } else {
      format_bytes(self.total_memory)
    }
  }

  /// Returns the number of logical processors available to this process, or zero when it cannot be read.
  fn count_logical_cpus() -> u32 {
    thread::available_parallelism().map_or(0, |it| it.get() as u32)
  }

  /// Returns the machine's physical memory in bytes, or zero when it cannot be read.
  fn read_total_memory() -> u64 {
    System::new().map_or(0, |mut system| {
      system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

      system.total_memory()
    })
  }
}
