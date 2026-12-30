use std::path::{Path, PathBuf};
use std::time::Instant;

use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{HostDestination, HostFileName, HostRelativePath, format_path};
use xrf_job::{JobOutcome, JobScope};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::json::translation_json_reader::TranslationJsonReader;
use crate::json::translation_json_render::TranslationJsonRender;
use crate::project::events::translation_emitter::TranslationEmitter;
use crate::project::events::translation_event::TranslationEvent;
use crate::project::parse::resolved_parse_scope::ResolvedParseScope;
use crate::project::parse::translation_merge_result::TranslationMergeResult;
use crate::project::parse::translation_merger::TranslationMerger;
use crate::project::parse::translation_parse_options::TranslationParseOptions;
use crate::project::parse::translation_parse_result::TranslationParseResult;
use crate::text::translation_json::TranslationJson;
use crate::xml::translation_identity::TranslationIdentity;
use crate::xml::translation_table_entry::TranslationTableEntry;
use crate::xml::translation_xml_reader::TranslationXmlReader;

/// Entries of one table by id, in declaration order.
type StringTableEntries = OrderedMap<String, String>;

/// Importer of X-Ray XML string tables into multi-language JSON sources.
pub struct TranslationParser;

impl TranslationParser {
  /// Job phase of an import.
  pub const PHASE: &str = "parse";

  /// Imports one language's string tables into JSON sources. A table or an existing source that cannot be read becomes a
  /// finding, and the import goes on with the next table.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted, the scope holds no table or directories of other languages, or
  /// a target cannot be written.
  pub fn parse(options: &TranslationParseOptions) -> XrfResult<TranslationParseResult> {
    Self::parse_in(&options.roots.to_search_plan()?.open()?, options)
  }

  /// Imports from roots that are already mounted.
  ///
  /// # Errors
  ///
  /// Returns an error whenever [`Self::parse`] does, except for mounting.
  pub fn parse_in(search: &XraySearch, options: &TranslationParseOptions) -> XrfResult<TranslationParseResult> {
    let started_at: Instant = Instant::now();
    let language: String = options.language.to_string();

    let mut result: TranslationParseResult = TranslationParseResult::new(&language, options.is_dry_run);

    let scope: ResolvedParseScope = ResolvedParseScope::resolve(search, options.prefix.as_deref(), options.language)?;

    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::ParseStarted {
      scope: &scope.describe(),
      language: &language,
      is_dry_run: options.is_dry_run,
    });

    let tables: XraySearch = search.clone().with_optional_prefix(Some(scope.prefix()))?;

    // Engine-identity order and not mount order, so runs compare across machines.
    let assets: Vec<XrayAsset> = tables
      .list_files()
      .into_iter()
      .filter(|asset| asset.get_logical_path().has_extension(XrayExtension::Xml))
      .filter(|asset| Self::is_selected(asset, options.file.as_deref()))
      .collect();

    // Refused, because a mistyped prefix or file name would otherwise look like a clean import.
    if assets.is_empty() {
      return Err(XrfError::invalid(format!(
        "No string tables to import at '{}'{}. Check the path, the language, and --prefix.",
        scope.describe(),
        options
          .file
          .as_deref()
          .map_or(String::new(), |file| format!(" matching '{file}'")),
      )));
    }

    let destination: HostDestination = HostDestination::new(&options.output_directory, options.link_policy);

    let parsing: JobScope = options.job.enter(Self::PHASE, Some(assets.len() as u64));

    for asset in &assets {
      // Each source is written whole through a staged replace, so stopping here leaves no file half-written.
      if options.job.is_cancelled() {
        result.outcome = JobOutcome::Cancelled;

        break;
      }

      options
        .job
        .set_detail(Some(asset.get_logical_path().as_str().to_owned()));

      Self::import_asset(&tables, asset, &scope, &language, &destination, options, &mut result)?;

      parsing.advance();
    }

    options.job.set_detail(None);

    result.finalize(started_at.elapsed());

    log::info!(
      "Parsed {} translation file(s) as '{language}' in {}",
      result.stats.files_read,
      xrf_units::format_duration(result.duration)
    );

    Ok(result)
  }

  /// Reads one string table and merges it into its JSON source.
  fn import_asset(
    search: &XraySearch,
    asset: &XrayAsset,
    scope: &ResolvedParseScope,
    language: &str,
    destination: &HostDestination,
    options: &TranslationParseOptions,
    result: &mut TranslationParseResult,
  ) -> XrfResult {
    let logical_path: &str = asset.get_logical_path().as_str();

    // The declared language takes the place of the directory name, which decides the code page of the bytes.
    let identity: TranslationIdentity<'_> = TranslationIdentity {
      file_name: asset.get_logical_path().file_name(),
      directory_name: Some(language),
    };

    let entries: Vec<TranslationTableEntry> = match search
      .read_asset(asset)
      .and_then(|data| TranslationXmlReader::parse_required(identity, &data))
    {
      Ok(entries) => entries,
      Err(error) => {
        result.stats.files_skipped += 1;
        result.record_finding(
          "translations.unreadable",
          logical_path,
          format!("Could not read this file, so its strings were not imported: {error}"),
        );

        return Ok(());
      }
    };

    if entries.is_empty() {
      result.stats.files_skipped += 1;
      result.record_finding(
        "translations.empty",
        logical_path,
        "This string table holds no entries, so no source was written for it",
      );

      return Ok(());
    }

    let relative: HostRelativePath = Self::target_path(scope, logical_path)?;
    let target: PathBuf = destination.resolve_file(&relative)?;
    let Some(existing) = Self::read_existing(&target, result) else {
      result.stats.files_skipped += 1;

      return Ok(());
    };

    result.stats.files_read += 1;
    result.stats.entries_read += entries.len() as u32;

    let entries: Vec<TranslationTableEntry> = Self::deduplicate(entries, logical_path, result);

    // Imported anyway, because a build writes the table flat, where the game finds it.
    if relative.as_path().components().count() > 1 {
      result.record_finding(
        "translations.nested",
        logical_path,
        "The game never loads this table: it opens every table by name in the language directory",
      );
    }

    let TranslationMergeResult { json: merged, outcome } =
      TranslationMerger::merge(existing, &entries, language, options.is_overwrite);

    outcome.record(&mut result.stats);

    Self::write_merged(&target, &relative, destination, &merged, options, result)
  }

  /// Keeps the last of each repeated id, as `CStringTable::Load` does.
  fn deduplicate(
    entries: Vec<TranslationTableEntry>,
    logical_path: &str,
    result: &mut TranslationParseResult,
  ) -> Vec<TranslationTableEntry> {
    let mut deduplicated: StringTableEntries = StringTableEntries::default();

    for TranslationTableEntry { id, text } in entries {
      if deduplicated.insert(id.clone(), text).is_some() {
        result.record_finding(
          "translations.duplicate",
          logical_path,
          format!("'{id}' appears more than once; the game uses the last one and the others are ignored"),
        );
      }
    }

    deduplicated
      .into_iter()
      .map(|(id, text)| TranslationTableEntry { id, text })
      .collect()
  }

  /// Returns whether a run narrowed to one table includes this asset.
  ///
  /// Compares only the file name, at any directory depth, and ignores case, because the VFS lower-cases logical paths.
  fn is_selected(asset: &XrayAsset, file: Option<&str>) -> bool {
    match file {
      Some(name) => asset.get_logical_path().file_name().eq_ignore_ascii_case(name),
      None => true,
    }
  }

  /// Returns the path of a table's JSON source below the output directory, which mirrors the table's path below the
  /// scope.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the logical path has no file name or is not a host path below the output directory.
  fn target_path(scope: &ResolvedParseScope, logical_path: &str) -> XrfResult<HostRelativePath> {
    let relative: HostRelativePath = HostRelativePath::new(
      logical_path
        .strip_prefix(scope.prefix())
        .map_or(logical_path, |rest| rest.trim_start_matches('\\')),
      "Translation table",
    )?;

    let stem: &str = relative
      .as_path()
      .file_stem()
      .and_then(|stem| stem.to_str())
      .ok_or_else(|| XrfError::invalid(format!("Translation source '{logical_path}' has no usable file name")))?;

    let file: HostFileName = HostFileName::new(stem, "Translation table")?.with_extension(XrayExtension::Json.as_str());

    Ok(relative.parent().unwrap_or_default().join(&file))
  }

  /// Reads the existing source, or returns an empty document when there is none. Records a finding and returns `None`
  /// for a source that cannot be read, which writing the table would replace.
  fn read_existing(target: &Path, result: &mut TranslationParseResult) -> Option<TranslationJson> {
    if !target.exists() {
      return Some(TranslationJson::default());
    }

    match xrf_fs::read(target).map_err(XrfError::from).and_then(|data| {
      let subject: String = format_path(target).to_string();

      TranslationJsonReader::parse(&subject, &data)
    }) {
      Ok(existing) => Some(existing),
      Err(error) => {
        result.record_path_finding(
          "translations.unmergeable",
          target,
          format!("Could not read the existing source, so nothing was merged into it: {error}"),
        );

        None
      }
    }
  }

  /// Writes the merged document, unless nothing changed or this is a dry run.
  fn write_merged(
    target: &Path,
    relative: &HostRelativePath,
    destination: &HostDestination,
    merged: &TranslationJson,
    options: &TranslationParseOptions,
    result: &mut TranslationParseResult,
  ) -> XrfResult {
    let render: TranslationJsonRender = TranslationJsonRender::render(target, merged, None)?;

    if !render.is_changed() {
      result.stats.files_unchanged += 1;

      TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::SourceUnchanged { path: target });

      return Ok(());
    }

    let is_new: bool = render.is_new();

    if is_new {
      result.stats.files_created += 1;
    } else {
      result.stats.files_updated += 1;
    }

    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::SourceWritten {
      path: target,
      is_new,
      is_dry_run: options.is_dry_run,
    });

    if options.is_dry_run {
      return Ok(());
    }

    // Created here and not by the staged writer, so the run's link policy applies to each directory.
    destination.create_root()?;
    destination.prepare_file(relative)?;

    render.write(target)?;

    Ok(())
  }
}
