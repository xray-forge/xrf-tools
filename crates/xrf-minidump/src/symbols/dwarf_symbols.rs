use std::borrow::Cow;

use addr2line::Loader;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::module::ModuleImage;
use crate::symbols::source_location::SourceLocation;

/// Symbols of a macOS module: its `.dSYM` beside it, else the object files it was linked from, else its symbol table.
pub(crate) struct DwarfSymbols;

impl DwarfSymbols {
  /// Returns the locations of each of `offsets` that the symbols of `image` name, the innermost inlined call first.
  ///
  /// # Errors
  ///
  /// Returns an error when the image's symbols cannot be read.
  pub(crate) fn locate(image: &ModuleImage, offsets: &[u32]) -> XrfResult<HashMap<u32, Vec<SourceLocation>>> {
    let loader: Loader = Loader::new(&image.path)
      .map_err(|error| XrfError::invalid(format!("'{}' has no readable symbols: {error}", image.path.display())))?;
    let mut located: HashMap<u32, Vec<SourceLocation>> = HashMap::default();

    for &offset in offsets {
      let locations: Vec<SourceLocation> = Self::locate_address(&loader, image.base, offset);

      if !locations.is_empty() {
        located.insert(offset, locations);
      }
    }

    Ok(located)
  }

  fn locate_address(loader: &Loader, base: u64, offset: u32) -> Vec<SourceLocation> {
    let address: u64 = base.saturating_add(u64::from(offset));
    let mut locations: Vec<SourceLocation> = Vec::new();

    if let Ok(mut frames) = loader.find_frames(address) {
      while let Ok(Some(frame)) = frames.next() {
        locations.push(SourceLocation {
          function: frame
            .function
            .as_ref()
            .and_then(|function| function.demangle().ok())
            .map(Cow::into_owned),
          file: frame
            .location
            .as_ref()
            .and_then(|location| location.file)
            .map(String::from),
          line: frame.location.as_ref().and_then(|location| location.line),
        });
      }
    }

    // Debug data may name a function without its path, which the symbol table always has. Inlined calls are not in it.
    // A stripped executable keeps one symbol, for its start, which would name every address.
    if let Some(symbol) = loader
      .find_symbol_info(address)
      .filter(|symbol| symbol.address() != base)
    {
      let name: String = addr2line::demangle_auto(Cow::Borrowed(symbol.name()), None).into_owned();

      match locations.last_mut() {
        Some(location) => location.function = Some(name),
        None => locations.push(SourceLocation {
          function: Some(name),
          ..SourceLocation::default()
        }),
      }
    }

    locations
  }
}
