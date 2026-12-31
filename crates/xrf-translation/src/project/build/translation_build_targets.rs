use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::{HostFileName, HostRelativePath, WrittenFiles, format_path, format_portable_path, resolve_absolute_path};
use xrf_vfs::XrayRoots;

use crate::json::translation_source_name::TranslationSourceName;
use crate::language::translation_language::TranslationLanguage;
use crate::project::build::translation_build_collision::TranslationBuildCollision;
use crate::project::build::translation_build_options::TranslationBuildOptions;

/// Targets of a build, and the checks made before it writes anything.
pub(crate) struct TranslationBuildTargets;

impl TranslationBuildTargets {
  /// Returns the table path of one source below the output directory: `<language>/<source name>.xml`, without the
  /// source's own directory.
  ///
  /// The engine needs the tables flat: `CStringTable::Init` lists `text\<language>\*.xml` and opens each by its bare
  /// file name in the language directory, so a nested table stops the game with "Can't find specified xml file".
  /// [`Self::validate`] refuses two sources of one name.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when `source` is not a source name or not a relative path.
  pub(crate) fn target_path(source: &str, language: TranslationLanguage) -> XrfResult<HostRelativePath> {
    let relative: HostRelativePath = HostRelativePath::new(source, "Translation source")?;

    let stem: String = relative
      .file_name()
      .and_then(TranslationSourceName::parse_stem)
      .ok_or_else(|| XrfError::invalid(format!("Translation source '{source}' is not a name this builds from")))?
      .to_owned();

    let file: HostFileName =
      HostFileName::new(&stem, "Translation source")?.with_extension(XrayExtension::Xml.as_str());

    Ok(HostRelativePath::new(&language.to_string(), "Translation language")?.join(&file))
  }

  /// Checks that no two sources write the same table.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming both sources and their target when two do.
  pub(crate) fn validate(sources: &[String], options: &TranslationBuildOptions) -> XrfResult {
    match Self::find_collision(sources, options.language)? {
      Some(TranslationBuildCollision {
        existing,
        source,
        target,
      }) => Err(XrfError::invalid(format!(
        "Translation sources '{existing}' and '{source}' both build to '{}', which the game loads by name alone",
        format_path(&options.output_directory.join(target.as_path())),
      ))),
      None => Ok(()),
    }
  }

  /// Refuses an unforced build when a table it writes is already in the output directory.
  ///
  /// # Errors
  ///
  /// Returns an already-exists error naming the tables found, or an error when a source is not a relative path or a
  /// directory cannot be listed.
  pub(crate) fn ensure_free(sources: &[String], options: &TranslationBuildOptions) -> XrfResult {
    let mut written: WrittenFiles = WrittenFiles::new(&options.output_directory);

    for source in sources {
      for language in Self::languages_for(source, options.language) {
        written = written.with_file(&Self::target_path(source, language)?.to_string());
      }
    }

    written.ensure_free(options.is_forced)
  }

  /// Finds the first two sources that write one table.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a source is not a relative path.
  pub(crate) fn find_collision(
    sources: &[String],
    language: TranslationLanguage,
  ) -> XrfResult<Option<TranslationBuildCollision>> {
    let mut target_sources: HashMap<String, &str> = HashMap::new();

    for source in sources {
      for language in Self::languages_for(source, language) {
        let target: HostRelativePath = Self::target_path(source, language)?;
        // Case is ignored, as the game's file system does.
        let target_key: String = format_portable_path(target.as_path()).to_lowercase();

        if let Some(existing) = target_sources.insert(target_key, source)
          && existing != source
        {
          return Ok(Some(TranslationBuildCollision {
            existing: existing.to_owned(),
            source: source.clone(),
            target,
          }));
        }
      }
    }

    Ok(None)
  }

  /// Returns every language a source builds to, or none when the name is not a source's.
  pub(crate) fn languages_for(source: &str, language: TranslationLanguage) -> Vec<TranslationLanguage> {
    if Path::new(source)
      .file_name()
      .and_then(TranslationSourceName::parse_stem)
      .is_none()
    {
      return Vec::new();
    }

    language.expand()
  }

  /// Checks that the output is outside every root the build reads.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the root that holds the output.
  pub(crate) fn ensure_output_outside_roots(roots: &XrayRoots, output: &Path) -> XrfResult {
    for root in &roots.roots {
      let source: &Path = &root.path;

      if !source.is_dir() {
        continue;
      }

      Self::ensure_output_outside_source(source, output)?;
    }

    Ok(())
  }

  /// Checks that the output is outside the source directory.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the output directory is inside the source directory.
  pub(crate) fn ensure_output_outside_source(source: &Path, output: &Path) -> XrfResult {
    let source_lexical: PathBuf = resolve_absolute_path(source)?;
    let output_lexical: PathBuf = resolve_absolute_path(output)?;
    let source_resolved: PathBuf = xrf_fs::canonicalize(source).unwrap_or_else(|_| source_lexical.clone());
    let output_resolved: PathBuf = xrf_fs::canonicalize(output).unwrap_or_else(|_| output_lexical.clone());

    if Self::is_within(&output_lexical, &source_lexical) || Self::is_within(&output_resolved, &source_resolved) {
      return Err(XrfError::invalid(format!(
        "Translation output '{}' must be outside source directory '{}'",
        format_path(output),
        format_path(source),
      )));
    }

    Ok(())
  }

  /// Returns whether `path` is `parent` or below it, compared by component.
  fn is_within(path: &Path, parent: &Path) -> bool {
    let path_components: Vec<String> = path
      .components()
      .map(|component| component.as_os_str().to_string_lossy().to_lowercase())
      .collect();
    let parent_components: Vec<String> = parent
      .components()
      .map(|component| component.as_os_str().to_string_lossy().to_lowercase())
      .collect();

    path_components.len() >= parent_components.len()
      && path_components
        .iter()
        .zip(parent_components.iter())
        .all(|(path_component, parent_component)| path_component == parent_component)
  }
}
