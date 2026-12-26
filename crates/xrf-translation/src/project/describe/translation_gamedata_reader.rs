use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_fs::format_portable_path;
use xrf_vfs::{XrayAsset, XrayDirectoryListing, XrayLogicalPath, XrayRoots, XraySearch};

use crate::language::translation_language::TranslationLanguage;
use crate::project::describe::translation_file::TranslationFile;
use crate::project::describe::translation_finding::TranslationFinding;
use crate::project::describe::translation_project_descriptor::TranslationProjectDescriptor;
use crate::project::describe::translation_project_mode::TranslationProjectMode;
use crate::project::describe::translation_source::TranslationSource;
use crate::text::translation_entry::TranslationEntry;
use crate::text::translation_variant::TranslationVariant;
use crate::xml::decoded_translation::DecodedTranslation;
use crate::xml::translation_identity::TranslationIdentity;
use crate::xml::translation_table_entry::TranslationTableEntry;
use crate::xml::translation_xml_reader::TranslationXmlReader;

/// Reader of a shipped text root, whose subdirectories are languages, as `CStringTable` loads it.
pub struct TranslationGamedataReader;

impl TranslationGamedataReader {
  /// Directory `CStringTable::FillLanguageToken` skips by name when it lists languages.
  pub(crate) const MAP_DESC_DIRECTORY: &str = "map_desc";

  /// Marker file without strings in each language directory of the vanilla engine, which does not count a directory
  /// holding only this as a language.
  pub(crate) const OPENXRAY_XML: &str = "openxray.xml";

  /// Mounts the roots and reads their text root; a file that cannot be read becomes a finding.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be mounted or the prefix is not a logical path.
  pub fn read(roots: &XrayRoots, prefix: &str) -> XrfResult<TranslationProjectDescriptor> {
    Self::read_in(&roots.to_search_plan()?.open()?, roots, prefix)
  }

  /// Reads a text root from roots that are already mounted.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a logical path.
  pub fn read_in(search: &XraySearch, roots: &XrayRoots, prefix: &str) -> XrfResult<TranslationProjectDescriptor> {
    // The search is not narrowed to the prefix, because the language directories below it are listed by name.
    let root: Option<XrayLogicalPath> = if prefix.is_empty() {
      None
    } else {
      Some(XrayLogicalPath::new(prefix)?)
    };

    let mut descriptor: TranslationProjectDescriptor = TranslationProjectDescriptor {
      mode: TranslationProjectMode::Gamedata,
      roots: roots.clone(),
      prefix: prefix.to_owned(),
      ..Default::default()
    };

    for language in Self::discover_languages(search, root.as_ref(), &mut descriptor.findings)? {
      let directory: XrayLogicalPath = Self::child(root.as_ref(), &language)?;
      let listing: XrayDirectoryListing = search.list_children(directory.as_str())?;
      let tables: Vec<XrayAsset> = listing.files.into_iter().filter(Self::is_string_table).collect();

      for asset in &tables {
        Self::merge_file(search, asset, &language, &mut descriptor);
      }

      Self::report_nested_tables(search, &directory, &mut descriptor.findings)?;

      // XRF knows the code page of the languages it builds. For another, the declaration of its first file is all there
      // is.
      let encoding: Option<String> = match TranslationLanguage::from_directory_name(&language) {
        Some(known) => Some(known.get_encoding_label().to_owned()),
        None => tables
          .first()
          .and_then(|asset| Self::read_declared_encoding(search, asset, &language)),
      };

      if let Some(encoding) = encoding {
        descriptor.encodings.insert(language.clone(), encoding);
      }

      descriptor.languages.push(language);
    }

    descriptor.files.sort_keys();
    descriptor.finalize_editable();

    Ok(descriptor)
  }

  /// Returns whether an asset in a language directory is a string table the engine loads.
  pub(crate) fn is_string_table(asset: &XrayAsset) -> bool {
    asset.get_logical_path().has_extension(XrayExtension::Xml)
  }

  fn merge_file(search: &XraySearch, asset: &XrayAsset, language: &str, descriptor: &mut TranslationProjectDescriptor) {
    let logical_path: &str = asset.get_logical_path().as_str();
    let name: String = asset.get_logical_path().file_name().to_owned();

    let entries: Vec<TranslationTableEntry> = match search
      .read_asset(asset)
      .and_then(|data| TranslationXmlReader::parse(Self::identity(asset, language), &data))
    {
      Ok(entries) => entries,
      Err(error) => {
        descriptor.findings.push(TranslationFinding::new(
          "translations.unreadable",
          Some(logical_path.to_owned()),
          format!("Could not read this file, so its strings are missing: {error}"),
        ));

        return;
      }
    };

    let file: &mut TranslationFile = descriptor.files.entry(name).or_default();

    file.sources.insert(
      language.to_owned(),
      TranslationSource::new(
        logical_path,
        asset.to_physical_path().as_deref().map(format_portable_path),
      ),
    );

    for TranslationTableEntry { id, text } in entries {
      let entry: &mut TranslationEntry = file.entries.entry(id.clone()).or_default();

      // The last occurrence wins, as in `CStringTable::Load`.
      if entry
        .insert(language.to_owned(), Some(TranslationVariant::String(text)))
        .is_some()
      {
        descriptor.findings.push(TranslationFinding::new(
          "translations.duplicate",
          Some(logical_path.to_owned()),
          format!("'{id}' appears more than once; the game uses the last one and the others are ignored"),
        ));
      }
    }
  }

  /// Reports every table nested below a language directory, and leaves its strings out of the project.
  ///
  /// The mask of `CStringTable::Init`, `text\<language>\*.xml`, crosses directories, but each table is then opened by
  /// its bare name in the language directory. A nested table stops the game with "Can't find specified xml file", or
  /// reads the table of the same name there a second time.
  fn report_nested_tables(
    search: &XraySearch,
    directory: &XrayLogicalPath,
    findings: &mut Vec<TranslationFinding>,
  ) -> XrfResult {
    for asset in search.clone().with_prefix(directory.as_str())?.list_files() {
      let path: &XrayLogicalPath = asset.get_logical_path();

      if !Self::is_string_table(&asset) || path.parent().as_ref() == Some(directory) {
        continue;
      }

      findings.push(TranslationFinding::new(
        "translations.nested",
        Some(path.as_str().to_owned()),
        format!(
          "The game opens this table as '{}\\{}', so its strings never load: it stops with \"Can't find specified xml \
           file\", or reads that file twice",
          directory,
          path.file_name()
        ),
      ));
    }

    Ok(())
  }

  /// Lists the language directories of the text root, sorted.
  ///
  /// Logical directories are listed, so a language split between a loose tree and an archive is one language.
  fn discover_languages(
    search: &XraySearch,
    root: Option<&XrayLogicalPath>,
    findings: &mut Vec<TranslationFinding>,
  ) -> XrfResult<Vec<String>> {
    let mut languages: Vec<String> = Vec::new();

    for name in search
      .list_children(root.map_or("", XrayLogicalPath::as_str))?
      .directories
    {
      if name.eq_ignore_ascii_case(Self::MAP_DESC_DIRECTORY) {
        continue;
      }

      let directory: XrayLogicalPath = Self::child(root, &name)?;
      let files: Vec<XrayAsset> = search.list_children(directory.as_str())?.files;

      if files.is_empty() {
        continue;
      }

      if files.len() == 1
        && files[0]
          .get_logical_path()
          .file_name()
          .eq_ignore_ascii_case(Self::OPENXRAY_XML)
      {
        continue;
      }

      if TranslationLanguage::from_str_single(&name).is_err() {
        findings.push(TranslationFinding::new(
          "translations.unknown-language",
          Some(directory.as_str().to_owned()),
          format!("'{name}' is a language the game loads but XRF does not build"),
        ));
      }

      languages.push(name);
    }

    languages.sort();

    Ok(languages)
  }

  /// Returns the logical path of a directory below the text root, or at the top level without a `prefix`.
  fn child(prefix: Option<&XrayLogicalPath>, name: &str) -> XrfResult<XrayLogicalPath> {
    match prefix {
      Some(prefix) => prefix.join(name),
      None => XrayLogicalPath::new(name),
    }
  }

  /// Returns the code page a string table declares.
  fn read_declared_encoding(search: &XraySearch, asset: &XrayAsset, language: &str) -> Option<String> {
    let data: Vec<u8> = search.read_asset(asset).ok()?;

    Some(
      DecodedTranslation::decode(Self::identity(asset, language), &data)
        .ok()?
        .encoding
        .name()
        .to_lowercase(),
    )
  }

  /// Returns the identity of a gamedata table, whose directory names its language.
  fn identity<'a>(asset: &'a XrayAsset, language: &'a str) -> TranslationIdentity<'a> {
    TranslationIdentity {
      file_name: asset.get_logical_path().file_name(),
      directory_name: Some(language),
    }
  }
}
