/// The logical processors a thread asks to run on, by the operating system's ids: a soft placement the scheduler keeps
/// where it can, never the hard limit of an affinity mask. None named is anywhere.
///
/// Applied on Windows (`SetThreadSelectedCpuSets`); elsewhere only anywhere is taken.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CpuSets {
  ids: Vec<u32>,
}

impl CpuSets {
  /// Every processor: no placement.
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

  /// Asks the operating system to run the calling thread on these; whether it took them.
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
