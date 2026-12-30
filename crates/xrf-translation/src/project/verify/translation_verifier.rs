use std::path::Path;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_fs::format_path;
use xrf_job::{JobOutcome, JobScope};
use xrf_vfs::{XrayAsset, XrayRoots, XraySearch};

use crate::json::translation_json_reader::TranslationJsonReader;
use crate::json::translation_source_name::TranslationSourceName;
use crate::language::translation_language::TranslationLanguage;
use crate::project::build::compiled::translation_table_compiler::TranslationTableCompiler;
use crate::project::build::translation_build_collision::TranslationBuildCollision;
use crate::project::build::translation_build_targets::TranslationBuildTargets;
use crate::project::describe::translation_finding::TranslationFinding;
use crate::project::events::translation_emitter::TranslationEmitter;
use crate::project::events::translation_event::TranslationEvent;
use crate::project::verify::translation_verify_language_summary::TranslationVerifyLanguageSummary;
use crate::project::verify::translation_verify_options::TranslationVerifyOptions;
use crate::project::verify::translation_verify_result::TranslationVerifyResult;
use crate::text::translation_json::TranslationJson;

/// Verifier of translation sources: finds every id without text in a requested language, and everything the game would
/// refuse or show wrong in the tables built from them.
pub struct TranslationVerifier;

impl TranslationVerifier {
  /// Job phase of a verification.
  pub const PHASE: &str = "verify";

  /// Verifies every translation source in the roots, reading the copy the engine would load of each.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, the prefix is not a logical path, or a source cannot be read.
  pub fn verify_roots(
    roots: &XrayRoots,
    prefix: Option<&str>,
    options: &TranslationVerifyOptions,
  ) -> XrfResult<TranslationVerifyResult> {
    Self::verify_roots_in(&roots.to_search_plan()?.open()?, prefix, options)
  }

  /// Verifies sources in roots that are already mounted.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a logical path, or a source cannot be read.
  pub fn verify_roots_in(
    search: &XraySearch,
    prefix: Option<&str>,
    options: &TranslationVerifyOptions,
  ) -> XrfResult<TranslationVerifyResult> {
    let sources: XraySearch = search.clone().with_optional_prefix(prefix)?;

    let started_at: Instant = Instant::now();
    let mut result: TranslationVerifyResult = TranslationVerifyResult::new();

    // Engine-identity order and not mount order, so results compare across runs and machines.
    let assets: Vec<XrayAsset> = sources
      .list_files()
      .into_iter()
      .filter(|asset| TranslationSourceName::is_name(asset.get_logical_path().file_name()))
      .collect();

    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::VerifyStarted { sources: assets.len() });

    let verifying: JobScope = options.job.enter(Self::PHASE, Some(assets.len() as u64));
    // Ids of each source, for the checks across sources.
    let mut defined: Vec<(String, Vec<String>)> = Vec::new();

    for asset in &assets {
      // The outcome tells that a cancelled verification covers only part of the sources.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      let logical_path: &str = asset.get_logical_path().as_str();

      options.job.set_detail(Some(logical_path.to_owned()));

      let parsed: TranslationJson = sources
        .read_asset(asset)
        .and_then(|data| TranslationJsonReader::parse(logical_path, &data))?;

      result.merge(Self::verify_parsed(logical_path, &parsed, options)?);
      defined.push((logical_path.to_owned(), parsed.into_keys().collect()));
      verifying.advance();
    }

    options.job.set_detail(None);

    result
      .engine_findings
      .extend(Self::find_cross_source_findings(&defined, options.language)?);
    result.duration = started_at.elapsed();

    log::info!(
      "Verified {} translation source(s) in {}",
      assets.len(),
      xrf_units::format_duration(result.duration)
    );

    Ok(result)
  }

  /// Verifies one host file, or skips it when it is not a multi-language JSON source.
  ///
  /// # Errors
  ///
  /// Returns an error when the source cannot be read or parsed.
  pub fn verify_file<P: AsRef<Path>>(
    path: &P,
    options: &TranslationVerifyOptions,
  ) -> XrfResult<TranslationVerifyResult> {
    // Matches the extension in any case, unlike a plain comparison.
    if !TranslationSourceName::is_path(path.as_ref()) {
      TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::FileSkipped { path: path.as_ref() });

      return Ok(TranslationVerifyResult::new());
    }

    let path_display: String = format_path(path.as_ref()).to_string();

    log::info!("Verifying JSON file {path_display}");

    let started_at: Instant = Instant::now();
    let parsed: TranslationJson = TranslationJsonReader::read(path.as_ref())?;
    let mut result: TranslationVerifyResult = Self::verify_parsed(&path_display, &parsed, options)?;

    result.duration = started_at.elapsed();

    Ok(result)
  }

  /// Records the ids one source lacks in each requested language, and what the game would refuse or show wrong in its
  /// tables.
  fn verify_parsed(
    subject: &str,
    parsed: &TranslationJson,
    options: &TranslationVerifyOptions,
  ) -> XrfResult<TranslationVerifyResult> {
    let emitter: TranslationEmitter<'_> = TranslationEmitter::of(options.listener.as_ref());
    let mut result: TranslationVerifyResult = TranslationVerifyResult::new();

    for language in options.language.expand() {
      let code: String = language.to_string();
      let mut missing: u32 = 0;

      for (key, entry) in parsed {
        // A `null` waits for a translation, so it counts as missing.
        if entry.get(&code).is_none_or(|translation| translation.is_none()) {
          missing += 1;

          emitter.emit(TranslationEvent::KeyMissing {
            key,
            language: &code,
            subject,
          });

          result.record_missing_translation(Path::new(subject), key, &code, options.is_detailed);
        }
      }

      for finding in TranslationTableCompiler::inspect(subject, parsed, language) {
        emitter.emit(TranslationEvent::FindingFound {
          subject,
          finding: &finding,
        });

        result.engine_findings.push(finding);
      }

      result.record_language_summary(TranslationVerifyLanguageSummary {
        file: subject.to_owned(),
        language: code,
        checked: parsed.len() as u32,
        missing,
      });
    }

    result.checked_translations_count = parsed.len() as u32;

    Ok(result)
  }

  /// Finds problems between sources: an id two of them define, whose winner depends on the engine's load order, and two
  /// that build to one table, which the game opens by name alone.
  fn find_cross_source_findings(
    sources: &[(String, Vec<String>)],
    language: TranslationLanguage,
  ) -> XrfResult<Vec<TranslationFinding>> {
    let mut findings: Vec<TranslationFinding> = Vec::new();
    let mut defined: Vec<(&str, &str)> = sources
      .iter()
      .flat_map(|(subject, ids)| ids.iter().map(move |id| (id.as_str(), subject.as_str())))
      .collect();

    defined.sort();

    for pair in defined.windows(2) {
      if pair[0].0 == pair[1].0 {
        findings.push(TranslationFinding::new(
          "translations.duplicate-across-files",
          Some(pair[1].1.to_owned()),
          format!(
            "'{}' is also defined in '{}', and which one the game shows depends on load order",
            pair[0].0, pair[0].1
          ),
        ));
      }
    }

    let names: Vec<String> = sources.iter().map(|(subject, _)| subject.clone()).collect();

    if let Some(TranslationBuildCollision {
      existing,
      source,
      target,
    }) = TranslationBuildTargets::find_collision(&names, language)?
    {
      findings.push(TranslationFinding::new(
        "translations.collision",
        Some(source),
        format!(
          "Builds to '{}' as '{existing}' does, and the game loads tables by name alone",
          format_path(target.as_path())
        ),
      ));
    }

    Ok(findings)
  }
}
