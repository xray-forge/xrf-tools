/// Reason the engine does not notice a departure from a well-formed chunk tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OgfResidueCause {
  /// Too few bytes for a chunk header.
  TrailingFragment,
  /// The bytes complete a motion reference path that the declared size of chunk 24 or 19 cut, past the count the loader
  /// reads.
  SplitMotionRef { path: String },
  /// The counted motion references of chunk 24 or 19 run past its declared size, where the loader's `r_stringZ` still
  /// reads them.
  UnderstatedMotionRefs { declared: u32 },
  /// A last motion refs chunk declares more bytes than the file holds, but its references end exactly at the end of the
  /// file.
  OverstatedMotionRefs { declared: u32 },
  /// A last LODs chunk declares more bytes than the file holds, but its line ends within the file. The loader's
  /// `r_string` stops there, after checking one more byte for a second line-end character.
  OverstatedLods { declared: u32 },
  /// Bytes after the last chunk start with an id no loader reads and a size past the end of the file, such as text
  /// appended to a visual. `find_chunk` skips them.
  UnreadTrailingChunk { id: u32 },
}

impl OgfResidueCause {
  /// Returns a stable identifier for reports.
  pub const fn as_str(&self) -> &'static str {
    match self {
      Self::TrailingFragment => "trailing-fragment",
      Self::SplitMotionRef { .. } => "split-motion-ref",
      Self::UnderstatedMotionRefs { .. } => "understated-motion-refs",
      Self::OverstatedMotionRefs { .. } => "overstated-motion-refs",
      Self::OverstatedLods { .. } => "overstated-lods",
      Self::UnreadTrailingChunk { .. } => "unread-trailing-chunk",
    }
  }

  /// Returns the motion reference path that normalizing discards, for [`Self::SplitMotionRef`] only.
  pub fn get_discarded_path(&self) -> Option<&str> {
    match self {
      Self::SplitMotionRef { path } => Some(path),
      Self::TrailingFragment
      | Self::UnderstatedMotionRefs { .. }
      | Self::OverstatedMotionRefs { .. }
      | Self::OverstatedLods { .. }
      | Self::UnreadTrailingChunk { .. } => None,
    }
  }
}
