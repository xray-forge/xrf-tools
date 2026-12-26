use std::time::Instant;

use xrf_error::XrfResult;
use xrf_fs::{HostDestination, StagedTree};
use xrf_job::JobScope;
use xrf_job::parallel::prelude::*;

use crate::description::{
  DescriptionSpriteOptions, DescriptionSpriteResult, TextureFileDescriptor, XmlDescriptionCollection,
};
use crate::report::SpriteNotice;

/// Work shared by packing and unpacking described sheets: selecting them, processing them in parallel, and reporting in
/// order.
pub(crate) struct DescriptionSpriteRun;

/// Outcome of processing one sheet.
struct SheetOutcome {
  notices: Vec<SpriteNotice>,
  result: XrfResult<DescriptionSpriteResult>,
}

impl DescriptionSpriteRun {
  /// Reads the descriptions `options` names and runs `process` on every selected sheet, once `check` has passed them
  /// all.
  ///
  /// Staged files are put in place only when every sheet succeeds, so a failure leaves every file as it was. The result
  /// does not depend on the number of workers: notices go out in selection order once all are done, and the error is
  /// the first in that order, after the notices up to it.
  ///
  /// # Errors
  ///
  /// Returns an error when a description or the selection is refused, `check` or `process` fails, or the staged files
  /// cannot be put in place.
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
