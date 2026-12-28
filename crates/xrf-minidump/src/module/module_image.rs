use std::ops::Range;
use std::path::PathBuf;

use framehop::{ExplicitModuleSectionInfo, Module};
use object::{Object, ObjectSection, ObjectSegment};
use xrf_error::{XrfError, XrfResult};

use crate::module::dump_module::DumpModule;
use crate::module::module_id::ModuleId;

/// Executable or library file, read for what unwinding a stack needs.
pub(crate) struct ModuleImage {
  pub(crate) path: PathBuf,
  pub(crate) id: Option<ModuleId>,
  /// Address the file states for its start.
  pub(crate) base: u64,
  /// Offsets of the functions with unwind information, in order; empty on macOS.
  functions: Vec<Range<u32>>,
  /// Sections for the unwinder, until it takes them.
  sections: ExplicitModuleSectionInfo<Vec<u8>>,
}

impl ModuleImage {
  /// Reads the file at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is no executable or library.
  pub(crate) fn read(path: PathBuf) -> XrfResult<Self> {
    let bytes: Vec<u8> = xrf_fs::read(&path)?;
    let invalid = |error: object::Error| XrfError::invalid(format!("'{}' is no executable: {error}", path.display()));
    let file: object::File<'_> = object::File::parse(&*bytes).map_err(invalid)?;
    let text_segment = file.segments().find(|segment| segment.name() == Ok(Some("__TEXT")));
    let base: u64 = text_segment
      .as_ref()
      .map_or_else(|| file.relative_address_base(), ObjectSegment::address);
    let id: Option<ModuleId> = match file.mach_uuid().map_err(invalid)? {
      Some(uuid) => Some(ModuleId::new(uuid, 0)),
      None => file
        .pdb_info()
        .map_err(invalid)?
        .map(|info| ModuleId::of_windows(info.guid(), info.age())),
    };
    let (text_svma, text): (Option<Range<u64>>, Option<Vec<u8>>) = Self::read_section(&file, "__text")
      .or_else(|| Self::read_section(&file, ".text"))
      .unzip();
    let (rdata_svma, rdata): (Option<Range<u64>>, Option<Vec<u8>>) = Self::read_section(&file, ".rdata").unzip();
    let (xdata_svma, xdata): (Option<Range<u64>>, Option<Vec<u8>>) = Self::read_section(&file, ".xdata").unzip();
    let pdata: Option<Vec<u8>> = Self::read_section(&file, ".pdata")
      .map(|(_, rows)| Self::keep_whole_functions(&rows, base, text_svma.clone().unwrap_or_default()));

    Ok(Self {
      id,
      base,
      functions: pdata.as_deref().map(Self::read_functions).unwrap_or_default(),
      sections: ExplicitModuleSectionInfo {
        base_svma: base,
        text_svma,
        text,
        stubs_svma: Self::find_section(&file, "__stubs"),
        stub_helper_svma: Self::find_section(&file, "__stub_helper"),
        unwind_info: Self::read_section(&file, "__unwind_info").map(|(_, bytes)| bytes),
        eh_frame_svma: Self::find_section(&file, "__eh_frame"),
        eh_frame: Self::read_section(&file, "__eh_frame").map(|(_, bytes)| bytes),
        text_segment_svma: text_segment
          .as_ref()
          .map(|segment| segment.address()..segment.address().saturating_add(segment.size())),
        pdata,
        rdata_svma,
        rdata,
        xdata_svma,
        xdata,
        ..ExplicitModuleSectionInfo::default()
      },
      path,
    })
  }

  /// Takes the image's sections as the unwinder needs them, at the address `module` was loaded at.
  pub(crate) fn take_unwind_module(&mut self, module: &DumpModule) -> Module<Vec<u8>> {
    Module::new(
      module.get_name(),
      module.address..module.address.saturating_add(module.size),
      module.address,
      std::mem::take(&mut self.sections),
    )
  }

  /// Returns whether the image lists its functions, as every 64-bit Windows one does.
  pub(crate) fn has_functions(&self) -> bool {
    !self.functions.is_empty()
  }

  /// Returns the start of the function that holds `offset`.
  pub(crate) fn find_function(&self, offset: u32) -> Option<u32> {
    let after: usize = self.functions.partition_point(|function| function.start <= offset);

    self
      .functions
      .get(after.checked_sub(1)?)
      .filter(|function| function.contains(&offset))
      .map(|function| function.start)
  }

  /// Reads the function table of a 64-bit Windows image.
  fn read_functions(pdata: &[u8]) -> Vec<Range<u32>> {
    let (rows, _) = pdata.as_chunks::<12>();

    rows.iter().map(Self::read_function).collect()
  }

  /// Reads a row of the function table: a start, an end and an unwind entry.
  fn read_function(&[a, b, c, d, e, f, g, h, ..]: &[u8; 12]) -> Range<u32> {
    u32::from_le_bytes([a, b, c, d])..u32::from_le_bytes([e, f, g, h])
  }

  /// Returns the rows of the function table without those of a damaged file, on which the unwinder would panic: with an
  /// end before the start, or in part outside the code at `text`.
  pub(crate) fn keep_whole_functions(pdata: &[u8], base: u64, text: Range<u64>) -> Vec<u8> {
    let (rows, _) = pdata.as_chunks::<12>();

    rows
      .iter()
      .filter(|row| {
        let function: Range<u32> = Self::read_function(row);
        let start: u64 = base.saturating_add(u64::from(function.start));
        let end: u64 = base.saturating_add(u64::from(function.end));
        let is_apart: bool = end <= text.start || start >= text.end;

        start < end && (is_apart || (start >= text.start && end <= text.end))
      })
      .flatten()
      .copied()
      .collect()
  }

  fn find_section(file: &object::File<'_>, name: &str) -> Option<Range<u64>> {
    let section = file.section_by_name(name)?;

    Some(section.address()..section.address().saturating_add(section.size()))
  }

  /// Returns the section's bytes in the file with their addresses, which are fewer than the section's where the file
  /// ends it early.
  fn read_section(file: &object::File<'_>, name: &str) -> Option<(Range<u64>, Vec<u8>)> {
    let section = file.section_by_name(name)?;
    let bytes: Vec<u8> = section.data().ok()?.to_vec();

    Some((
      section.address()..section.address().saturating_add(bytes.len() as u64),
      bytes,
    ))
  }
}
