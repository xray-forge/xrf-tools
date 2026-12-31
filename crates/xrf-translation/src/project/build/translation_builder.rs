use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostDestination, HostRelativePath, StagedTree, format_path};
use xrf_job::{JobOutcome, JobScope};
use xrf_vfs::{XrayAsset, XrayRoots, XraySearch};

use crate::json::translation_json_reader::TranslationJsonReader;
use crate::json::translation_source_name::TranslationSourceName;
use crate::project::build::compiled::translation_table_compiler::TranslationTableCompiler;
use crate::project::build::translation_build_options::TranslationBuildOptions;
use crate::project::build::translation_build_result::TranslationBuildResult;
use crate::project::build::translation_build_targets::TranslationBuildTargets;
use crate::project::events::translation_emitter::TranslationEmitter;
use crate::project::events::translation_event::TranslationEvent;
use crate::text::translation_json::TranslationJson;

/// Compiler of translation sources into the per-language string tables the game loads.
pub struct TranslationBuilder;

impl TranslationBuilder {
  /// Job phase of a build.
  pub const PHASE: &str = "build";

  /// Builds every translation source in the roots.
  ///
  /// # Errors
  ///
  /// Returns an error for colliding targets, for output inside a source root, for a table that exists unforced, or when
  /// a source cannot be read, compiled or written.
  pub fn build_roots(
    roots: &XrayRoots,
    prefix: Option<&str>,
    options: &TranslationBuildOptions,
  ) -> XrfResult<TranslationBuildResult> {
    TranslationBuildTargets::ensure_output_outside_roots(roots, &options.output_directory)?;

    Self::build_roots_in(&roots.to_search_plan()?.open()?, prefix, options)
  }

  /// Builds every translation source of a mounted search, without checking that the output is outside its roots.
  ///
  /// # Errors
  ///
  /// Returns an error for colliding targets, for a table that exists unforced, or when a source cannot be read,
  /// compiled or written.
  pub fn build_roots_in(
    search: &XraySearch,
    prefix: Option<&str>,
    options: &TranslationBuildOptions,
  ) -> XrfResult<TranslationBuildResult> {
    let sources: XraySearch = search.clone().with_optional_prefix(prefix)?;

    let started_at: Instant = Instant::now();
    let mut result: TranslationBuildResult = TranslationBuildResult::new();

    // Engine-identity order and not mount order, so builds compare across runs and machines.
    let assets: Vec<XrayAsset> = sources
      .list_files()
      .into_iter()
      .filter(|asset| TranslationSourceName::is_name(asset.get_logical_path().file_name()))
      .collect();

    let names: Vec<String> = assets
      .iter()
      .map(|asset| asset.get_logical_path().as_str().to_owned())
      .collect();

    TranslationBuildTargets::validate(&names, options)?;
    TranslationBuildTargets::ensure_free(&names, options)?;

    let tables: StagedTree = StagedTree::open(&HostDestination::new(&options.output_directory, options.link_policy))?;

    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::BuildStarted { sources: assets.len() });

    let building: JobScope = options.job.enter(Self::PHASE, Some(assets.len() as u64));

    for asset in &assets {
      // A cancelled build still publishes the tables it finished.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      let logical_path: &str = asset.get_logical_path().as_str();

      options.job.set_detail(Some(logical_path.to_owned()));

      let parsed: TranslationJson = sources
        .read_asset(asset)
        .and_then(|data| TranslationJsonReader::parse(logical_path, &data))?;

      result.sources += 1;

      Self::build_parsed(
        &format_path(Path::new(logical_path)).to_string(),
        logical_path,
        &parsed,
        &tables,
        options,
        &mut result,
      )?;

      building.advance();
    }

    options.job.set_detail(None);
    tables.publish()?;

    result.duration = started_at.elapsed();

    log::info!(
      "Built {} string table(s) from {} source(s) in {}",
      result.files,
      result.sources,
      xrf_units::format_duration(result.duration)
    );

    Ok(result)
  }

  /// Builds one source from a host path.
  ///
  /// # Errors
  ///
  /// Returns an error when a table exists unforced, or the source cannot be read, compiled or written.
  pub fn build_file<P: AsRef<Path>>(path: &P, options: &TranslationBuildOptions) -> XrfResult<TranslationBuildResult> {
    let started_at: Instant = Instant::now();
    let mut result: TranslationBuildResult = TranslationBuildResult::new();

    // Matches the extension in any case, unlike a plain comparison.
    if TranslationSourceName::is_path(path.as_ref()) {
      // Only the file name reaches the target, since a parent component would write outside the output directory.
      let name: &str = path.as_ref().file_name().and_then(OsStr::to_str).ok_or_else(|| {
        XrfError::invalid(format!(
          "Translation source '{}' has no file name to build to",
          format_path(path.as_ref())
        ))
      })?;

      let names: [String; 1] = [name.to_owned()];

      TranslationBuildTargets::validate(&names, options)?;
      TranslationBuildTargets::ensure_free(&names, options)?;

      let parsed: TranslationJson = TranslationJsonReader::read(path.as_ref())?;
      let tables: StagedTree = StagedTree::open(&HostDestination::new(&options.output_directory, options.link_policy))?;

      result.sources += 1;

      Self::build_parsed(
        &format_path(path.as_ref()).to_string(),
        name,
        &parsed,
        &tables,
        options,
        &mut result,
      )?;
      tables.publish()?;
    } else {
      TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::FileSkipped { path: path.as_ref() });
    }

    result.duration = started_at.elapsed();

    Ok(result)
  }

  /// Compiles one parsed source into a string table per requested language, staged in `tables`.
  ///
  /// `subject` names the source in messages, and `target_name` names its tables.
  fn build_parsed(
    subject: &str,
    target_name: &str,
    parsed: &TranslationJson,
    tables: &StagedTree,
    options: &TranslationBuildOptions,
    result: &mut TranslationBuildResult,
  ) -> XrfResult {
    let emitter: TranslationEmitter<'_> = TranslationEmitter::of(options.listener.as_ref());

    emitter.emit(TranslationEvent::SourceBuilding { subject });

    for language in TranslationBuildTargets::languages_for(target_name, options.language) {
      let data: Vec<u8> = TranslationTableCompiler::compile(subject, parsed, language, options.is_sorted)?;
      let target: HostRelativePath = TranslationBuildTargets::target_path(target_name, language)?;

      if emitter.is_listening() {
        emitter.emit(TranslationEvent::TableWriting {
          path: &options.output_directory.join(&target),
        });
      }

      tables.write_file(&target, |file| Ok(file.write_all(&data)?))?;

      result.record_built_file(&language.to_string(), parsed.len() as u32);
    }

    Ok(())
  }
}
