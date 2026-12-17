use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxResolution, LtxSourceEditor, Section};
use xrf_text::XrayEncoding;
use xrf_vfs::{XrayLogicalPath, XraySearch, XrayTransaction};

/// Changes sections of a resolved tree of configs, each in the file declaring it, and hands every changed file over as
/// one transaction; every line not asked to change stays as it was, and a file that reads as it did is not written. What
/// it wrote is not in the resolution it was given.
#[derive(Clone, Debug)]
pub struct LtxTreeEditor<'a> {
  configs: &'a LtxResolution,
  search: &'a XraySearch,
  /// Each file opened, with its text as read.
  files: OrderedMap<XrayLogicalPath, (String, LtxSourceEditor)>,
}

impl<'a> LtxTreeEditor<'a> {
  const ENCODING: XrayEncoding = XrayEncoding::WINDOWS_1251;

  /// Edits the files `configs` were resolved from among those of `search`.
  pub fn new(configs: &'a LtxResolution, search: &'a XraySearch) -> Self {
    Self {
      configs,
      search,
      files: OrderedMap::default(),
    }
  }

  /// Writes `value` as the field `key` of `section`, in the file declaring it.
  ///
  /// # Errors
  ///
  /// Returns an error when no file declares `section`, its file is not one that can be edited, or `value` would not
  /// read back as it is.
  pub fn set(&mut self, section: &str, key: &str, value: &str) -> XrfResult {
    self.open(section)?.set(section, key, value)
  }

  /// Makes `fields` the only ones of `section`, in the file declaring it, or of a new one at the end of the file that
  /// declares `beside`.
  ///
  /// # Errors
  ///
  /// As [`Self::set`].
  pub fn set_section(&mut self, section: &str, beside: &str, fields: &[(String, String)]) -> XrfResult {
    let declared: &str = match self.configs.ltx.section(section) {
      Some(_) => section,
      None => beside,
    };

    self.open(declared)?.set_section(section, fields)
  }

  /// The files changed, in the order they were.
  pub fn list_files(&self) -> impl Iterator<Item = &XrayLogicalPath> {
    self.iter_changed().map(|(path, _)| path)
  }

  /// What commits every change at once: refused where a file it writes is archived, or where the search records what is
  /// read of it and any of that has moved.
  ///
  /// # Errors
  ///
  /// Returns an error when a changed file holds a character its encoding has not.
  pub fn into_transaction(self) -> XrfResult<XrayTransaction> {
    let transaction: XrayTransaction = XrayTransaction::new(self.search).with_write_in_place();
    let transaction: XrayTransaction = match self.search.get_record() {
      Some(record) => transaction.with_expected(record),
      None => transaction,
    };

    self.iter_changed().try_fold(transaction, |transaction, (path, text)| {
      transaction.with_write(path.as_str(), Self::ENCODING.encode_owned(text)?)
    })
  }

  /// Each file whose text is not what was read, with its text now.
  fn iter_changed(&self) -> impl Iterator<Item = (&XrayLogicalPath, String)> {
    self
      .files
      .iter()
      .map(|(path, (read, file))| (path, read, file.get_text()))
      .filter(|(_, read, text)| text != *read)
      .map(|(path, _, text)| (path, text))
  }

  /// The file declaring `section`, read where no change was made to it yet.
  fn open(&mut self, section: &str) -> XrfResult<&mut LtxSourceEditor> {
    let path: XrayLogicalPath = self
      .configs
      .ltx
      .section(section)
      .and_then(Section::get_origin)
      .ok_or_else(|| XrfError::not_found(format!("No file is known to declare [{section}]")))
      .and_then(XrayLogicalPath::new)?;

    if !self.files.contains_key(&path) {
      let text: String = self.read(&path)?;
      let file: LtxSourceEditor = LtxSourceEditor::new(&text)?;

      self.files.insert(path.clone(), (text, file));
    }

    Ok(&mut self.files[&path].1)
  }

  /// The text of the file at `path`, which has to read back as the same bytes.
  fn read(&self, path: &XrayLogicalPath) -> XrfResult<String> {
    let bytes: Vec<u8> = self.search.read(path.as_str())?;
    let text: String = Self::ENCODING.decode(&bytes)?;

    if Self::ENCODING.encode(&text)? != bytes {
      return Err(XrfError::invalid(format!(
        "'{path}' is not written in {}, so it is left to be changed by hand",
        Self::ENCODING.name()
      )));
    }

    Ok(text)
  }
}
