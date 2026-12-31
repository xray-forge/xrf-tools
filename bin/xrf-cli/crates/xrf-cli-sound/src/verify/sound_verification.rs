use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_report::Finding;
use xrf_sound_definition::{SoundDefinition, SoundRule};

use crate::verify::recording_check::RecordingCheck;
use crate::verify::sound_definition_check::SoundDefinitionCheck;
use crate::verify::sound_tree::SoundTree;

/// Check of the sound files of one tree and of their definitions.
pub(crate) struct SoundVerification {
  pub(crate) files: usize,
  /// Definitions of sounds.
  pub(crate) sounds: usize,
  pub(crate) rules: usize,
  /// Findings of the files by path, then those of the definitions.
  pub(crate) findings: Vec<Finding>,
  pub(crate) duration: Duration,
}

impl SoundVerification {
  /// Checks the tree `input`. Sounds and definitions that it does not have are taken from `roots`. The faults that these
  /// have without it are not reported.
  ///
  /// # Errors
  ///
  /// Returns an error when there is nothing to check, or a root or a definition file does not read.
  pub(crate) fn run(input: &Path, roots: &[PathBuf]) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let tree: SoundTree = SoundTree::open(input, roots)?;
    let definitions: SoundDefinitionCheck<'_> = SoundDefinitionCheck::read(&tree)?;
    let roots: Option<SoundTree> = tree.find_base();
    let base: Option<SoundDefinitionCheck<'_>> = roots.as_ref().map(SoundDefinitionCheck::read).transpose()?;
    let mut findings: Vec<Finding> = RecordingCheck { tree: &tree }.check();

    findings.extend(definitions.check(base.as_ref())?);

    Ok(Self {
      files: tree.recordings.len(),
      sounds: definitions.count(SoundDefinition::KIND),
      rules: definitions.count(SoundRule::KIND),
      findings,
      duration: started.elapsed(),
    })
  }
}
