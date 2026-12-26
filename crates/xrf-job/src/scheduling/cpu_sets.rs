/// Logical processors a thread asks to run on, by the operating system's ids; an empty list means anywhere.
///
/// It is a preference the scheduler follows where it can, not a hard affinity mask. It works on Windows
/// (`SetThreadSelectedCpuSets`); elsewhere only an empty list is accepted.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CpuSets {
  ids: Vec<u32>,
}

impl CpuSets {
  /// Empty list, which places a thread on any processor.
  pub const ANYWHERE: Self = Self { ids: Vec::new() };

  pub fn new(ids: Vec<u32>) -> Self {
    Self { ids }
  }

  pub fn get_ids(&self) -> &[u32] {
    &self.ids
  }

  pub fn is_anywhere(&self) -> bool {
    self.ids.is_empty()
  }

  /// Asks the operating system to run the calling thread on these processors, and returns whether it accepted.
  pub fn select_for_current_thread(&self) -> bool {
    #[cfg(windows)]
    {
      crate::scheduling::windows_cpu_sets::WindowsCpuSets::select_for_current_thread(&self.ids)
    }

    #[cfg(not(windows))]
    {
      self.is_anywhere()
    }
  }
}
