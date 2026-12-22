use std::time::Instant;

use xrf_error::XrfResult;
use xrf_fs::{HostDestination, StagedTree};
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;

use crate::description::{
  DescriptionSpriteOptions, DescriptionSpriteResult, TextureFileDescriptor, XmlDescriptionCollection,
};
use crate::report::SpriteNotice;

/// What both directions over described sheets share: selecting the sheets, working on them at once and answering for
/// them in order.
pub(crate) struct DescriptionSpriteRun;

/// What working on one sheet came to.
struct SheetOutcome {
  notices: Vec<SpriteNotice>,
  result: XrfResult<DescriptionSpriteResult>,
}

impl DescriptionSpriteRun {
  /// Reads the descriptions `options` names and works on every sheet selected through `process`, a worker each, once
  /// `check` has passed them all. What `process` stages is put in place only when every sheet went through, so a sheet
  /// that fails leaves every file as it was.
  ///
  /// What a run answers does not depend on how wide it is: every sheet is worked on, notices are handed out in
  /// selection order once all are done, and a failure is the first one in that order, after the notices met up to it.
  ///
  /// # Errors
  ///
  /// Returns an error when a description or the selection is refused, where `check` or `process` does, or when what was
  /// staged cannot be put in place.
  pub(crate) fn run(
    options: &DescriptionSpriteOptions,
    phase: &str,
    check: impl FnOnce(&[&TextureFileDescriptor]) -> XrfResult,
    process: impl Fn(&TextureFileDescriptor, &StagedTree, &mut Vec<SpriteNotice>) -> XrfResult<DescriptionSpriteResult>
    + Sync,
  ) -> XrfResult<DescriptionSpriteResult> {
    let started_at: Instant = Instant::now();
    let descriptions: XmlDescriptionCollection = XmlDescriptionCollection::read(options)?;
    let selected: Vec<&TextureFileDescriptor> = descriptions.select_files(options)?;

    check(&selected)?;

    let working: JobScope = options.job.enter(phase, Some(selected.len() as u64));
    let outputs: StagedTree = StagedTree::open(&HostDestination::new(&options.output_path, options.link_policy))?;
    let outcomes: Vec<SheetOutcome> = selected
      .par_iter()
      .map(|file| {
        let mut notices: Vec<SpriteNotice> = Vec::new();
        let result: XrfResult<DescriptionSpriteResult> = process(file, &outputs, &mut notices);

        working.advance();

        SheetOutcome { notices, result }
      })
      .collect();
    let mut total: DescriptionSpriteResult = DescriptionSpriteResult::default();

    for outcome in outcomes {
      for notice in &outcome.notices {
        notice.hand_to(options.listener.as_ref());
      }

      total = total.merged(outcome.result?);
    }

    outputs.publish()?;

    Ok(DescriptionSpriteResult {
      duration: started_at.elapsed(),
      ..total
    })
  }
}
