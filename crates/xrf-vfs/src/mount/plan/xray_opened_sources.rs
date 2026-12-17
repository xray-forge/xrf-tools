use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;

use crate::mount::XrayPlannedMount;
use crate::source::XrayAssetSource;

/// Planned sources opened ahead of their mounting, so that walking a tree holds no lock and can use every worker. The
/// default holds none, which leaves each to be opened where it is mounted.
#[derive(Debug, Default)]
pub(crate) struct XrayOpenedSources {
  sources: Vec<OpenedSource>,
  /// Whether every source asked for is here, opened or failed.
  is_whole: bool,
}

#[derive(Debug)]
struct OpenedSource {
  planned: XrayPlannedMount,
  answer: XrfResult<Box<dyn XrayAssetSource>>,
}

impl XrayOpenedSources {
  /// Opens each of `planned` once, in parallel on the caller's pool, leaving out a directory with a commit's journal in
  /// it, which only its mounting may settle. The caller holds no lock: its thread may take other jobs meanwhile.
  pub(crate) fn open<'a>(planned: impl Iterator<Item = &'a XrayPlannedMount>) -> Self {
    let mut distinct: Vec<&XrayPlannedMount> = Vec::new();

    // The first of two naming one source decides what it leaves out, as the first mounted of them does.
    for planned in planned {
      if !distinct.iter().any(|other| other.is_same_source(planned)) {
        distinct.push(planned);
      }
    }

    let sources: Vec<OpenedSource> = distinct
      .par_iter()
      .filter_map(|planned| {
        Some(OpenedSource {
          planned: (*planned).clone(),
          answer: planned.open_unsettled().transpose()?,
        })
      })
      .collect();

    Self {
      is_whole: sources.len() == distinct.len(),
      sources,
    }
  }

  /// Whether mounting what was asked for opens nothing more.
  pub(crate) fn is_whole(&self) -> bool {
    self.is_whole
  }

  /// Takes what opening `planned` answered; `None` where it was not opened.
  pub(crate) fn take(&mut self, planned: &XrayPlannedMount) -> Option<XrfResult<Box<dyn XrayAssetSource>>> {
    let index: usize = self
      .sources
      .iter()
      .position(|opened| opened.planned.is_same_source(planned))?;

    Some(self.sources.swap_remove(index).answer)
  }
}
