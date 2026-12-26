use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;

use crate::mount::XrayPlannedMount;
use crate::source::XrayAssetSource;

/// Planned sources opened before they are mounted, so a tree is walked under no lock and on every worker. The default
/// holds none, so each source is opened when it is mounted.
#[derive(Debug, Default)]
pub(crate) struct XrayOpenedSources {
  sources: Vec<OpenedSource>,
  /// Whether every source asked for is held here, opened or failed.
  is_whole: bool,
}

#[derive(Debug)]
struct OpenedSource {
  planned: XrayPlannedMount,
  answer: XrfResult<Box<dyn XrayAssetSource>>,
}

impl XrayOpenedSources {
  /// Opens each distinct source of `planned` in parallel on the caller's pool. A directory holding a commit journal is
  /// left out, because only mounting may settle it. Call it under no lock: the calling thread may run other jobs
  /// meanwhile.
  pub(crate) fn open<'a>(planned: impl Iterator<Item = &'a XrayPlannedMount>) -> Self {
    let mut distinct: Vec<&XrayPlannedMount> = Vec::new();

    // Of two mounts naming one source, the first decides the ignored prefixes, as when mounting.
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

  /// Returns whether mounting the requested sources opens nothing more.
  pub(crate) fn is_whole(&self) -> bool {
    self.is_whole
  }

  /// Takes the result of opening `planned`, or `None` when it was not opened here.
  pub(crate) fn take(&mut self, planned: &XrayPlannedMount) -> Option<XrfResult<Box<dyn XrayAssetSource>>> {
    let index: usize = self
      .sources
      .iter()
      .position(|opened| opened.planned.is_same_source(planned))?;

    Some(self.sources.swap_remove(index).answer)
  }
}
