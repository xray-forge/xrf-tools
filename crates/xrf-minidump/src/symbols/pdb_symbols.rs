use std::path::Path;

use pdb_addr2line::pdb::PDB;
use pdb_addr2line::{Context, ContextPdbData};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;

use crate::symbols::source_location::SourceLocation;

/// Symbols of a Windows module, in a `.pdb`.
pub(crate) struct PdbSymbols;

impl PdbSymbols {
  /// Reads the GUID of the `.pdb` at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read as a `.pdb`.
  pub(crate) fn read_guid(path: &Path) -> XrfResult<[u8; 16]> {
    let guid = PDB::open(File::open(path)?).and_then(|mut pdb| Ok(pdb.pdb_information()?.guid));

    guid
      .map(|guid| *guid.as_bytes())
      .map_err(|error| Self::invalid(path, &error))
  }

  /// Returns the locations of each of `offsets` that the `.pdb` at `path` names, the innermost inlined call first.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read as a `.pdb`.
  pub(crate) fn locate(path: &Path, offsets: &[u32]) -> XrfResult<HashMap<u32, Vec<SourceLocation>>> {
    let pdb: PDB<'_, File> = PDB::open(File::open(path)?).map_err(|error| Self::invalid(path, &error))?;
    let data: ContextPdbData<'_, '_, File> =
      ContextPdbData::try_from_pdb(pdb).map_err(|error| Self::invalid(path, &error))?;
    let context: Context<'_, '_> = data.make_context().map_err(|error| Self::invalid(path, &error))?;
    let mut located: HashMap<u32, Vec<SourceLocation>> = HashMap::default();

    for &offset in offsets {
      // A function whose own records are damaged leaves the rest readable.
      let Ok(Some(found)) = context.find_frames(offset) else {
        continue;
      };
      let locations: Vec<SourceLocation> = found
        .frames
        .into_iter()
        .map(|frame| SourceLocation {
          function: frame.function,
          file: frame.file.map(|file| file.into_owned()),
          line: frame.line,
        })
        .collect();

      located.insert(offset, locations);
    }

    Ok(located)
  }

  fn invalid(path: &Path, error: &impl std::fmt::Display) -> XrfError {
    XrfError::invalid(format!("'{}' cannot be read as symbols: {error}", path.display()))
  }
}
