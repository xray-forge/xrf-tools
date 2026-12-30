use std::path::Path;
use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_fs::walkdir::{DirEntry, WalkDir};

use crate::json::translation_json_reader::TranslationJsonReader;
use crate::json::translation_json_render::TranslationJsonRender;
use crate::json::translation_source_name::TranslationSourceName;
use crate::language::translation_language::TranslationLanguage;
use crate::project::events::translation_emitter::TranslationEmitter;
use crate::project::events::translation_event::TranslationEvent;
use crate::project::initialize::translation_initialize_options::TranslationInitializeOptions;
use crate::project::initialize::translation_initialize_result::TranslationInitializeResult;
use crate::text::translation_json::TranslationJson;

/// Initializer that gives every id an explicit `null` for each supported language it has no text for.
pub struct TranslationInitializer;

impl TranslationInitializer {
  /// Initializes the source or tree at `path` with default options.
  ///
  /// # Errors
  ///
  /// Returns an error whenever [`Self::initialize_opt`] does.
  pub fn initialize(path: &Path) -> XrfResult<TranslationInitializeResult> {
    Self::initialize_opt(path, TranslationInitializeOptions::default())
  }

  /// Initializes the source or tree at `path`.
  ///
  /// Only a source that gained an entry is rewritten, and its ids are not reordered; `TranslationFormatter` does that.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be walked, or a source cannot be read or replaced.
  pub fn initialize_opt(path: &Path, options: TranslationInitializeOptions) -> XrfResult<TranslationInitializeResult> {
    let started_at: Instant = Instant::now();

    let mut result: TranslationInitializeResult = if path.is_dir() {
      Self::initialize_directory(path, &options)?
    } else {
      Self::initialize_file(path, &options)?
    };

    result.duration = started_at.elapsed();

    log::info!(
      "Initialized {} of {} translation source(s) at {} in {}, {} key(s) added",
      result.files_initialized,
      result.files_read,
      format_path(path),
      xrf_units::format_duration(result.duration),
      result.keys_added
    );

    Ok(result)
  }

  /// Initializes every source below a directory.
  fn initialize_directory(
    directory: &Path,
    options: &TranslationInitializeOptions,
  ) -> XrfResult<TranslationInitializeResult> {
    TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::InitializeStarted { directory });

    let mut result: TranslationInitializeResult = TranslationInitializeResult::new();

    for entry in WalkDir::new(directory).sort_by_file_name() {
      // A filesystem loop is a walk error without an IO source.
      let entry: DirEntry = entry.map_err(|error| {
        let message: String = format!(
          "Failed to walk translation directory '{}': {error}",
          format_path(directory)
        );

        match error.io_error() {
          Some(cause) => XrfError::io(message, cause.kind()),
          None => XrfError::invalid(message),
        }
      })?;

      if entry.path().is_file() {
        result.merge(&Self::initialize_file(entry.path(), options)?);
      }
    }

    Ok(result)
  }

  /// Initializes one source, or skips a file that is not a multi-language JSON source.
  fn initialize_file(path: &Path, options: &TranslationInitializeOptions) -> XrfResult<TranslationInitializeResult> {
    // Matches the extension in any case, unlike a plain comparison.
    if !TranslationSourceName::is_path(path) {
      TranslationEmitter::of(options.listener.as_ref()).emit(TranslationEvent::FileSkipped { path });

      return Ok(TranslationInitializeResult {
        files_skipped: 1,
        ..TranslationInitializeResult::new()
      });
    }

    let emitter: TranslationEmitter<'_> = TranslationEmitter::of(options.listener.as_ref());
    let mut parsed: TranslationJson = TranslationJsonReader::read(path)?;
    let mut keys_added: u32 = 0;

    for (id, entry) in &mut parsed {
      for language in TranslationLanguage::LANGUAGES {
        let code: String = language.to_string();

        if !entry.contains_key(&code) {
          keys_added += 1;

          emitter.emit(TranslationEvent::KeyInitialized { id, language: &code });

          entry.insert(code, None);
        }
      }
    }

    if keys_added > 0 {
      TranslationJsonRender::write_document(path, &parsed, None)?;
    }

    Ok(TranslationInitializeResult {
      files_read: 1,
      files_initialized: u32::from(keys_added > 0),
      keys_added,
      ..TranslationInitializeResult::new()
    })
  }
}
