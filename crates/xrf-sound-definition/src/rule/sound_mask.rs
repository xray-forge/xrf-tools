use xrf_error::{XrfError, XrfResult};
use xrf_text::Wildcard;
use xrf_vfs::XrayLogicalPath;

/// Path of a sound under `sounds` without the extension, where `*` stands for any characters but a `\`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundMask {
  mask: XrayLogicalPath,
}

impl SoundMask {
  /// Creates a mask, which takes either slash and any case.
  ///
  /// # Errors
  ///
  /// Returns an error when `mask` is no path or has a `?`, which no file's name has.
  pub fn new(mask: &str) -> XrfResult<Self> {
    if mask.contains(Wildcard::ONE) {
      return Err(XrfError::invalid(format!(
        "the mask '{mask}' has a ?, which no sound has: only * stands for others"
      )));
    }

    Ok(Self {
      mask: XrayLogicalPath::new(mask)?,
    })
  }

  pub fn as_str(&self) -> &str {
    self.mask.as_str()
  }

  /// Returns whether the mask names one sound.
  pub fn is_exact(&self) -> bool {
    !self.as_str().contains(Wildcard::ANY)
  }

  /// Returns the number of characters that a sound has to have as written.
  pub(crate) fn count_literals(&self) -> usize {
    self.as_str().chars().filter(|it| *it != Wildcard::ANY).count()
  }

  /// Returns whether the mask fits the whole of `sound`, a normalized path.
  pub(crate) fn matches(&self, sound: &str) -> bool {
    let mut names = sound.split('\\');

    self
      .as_str()
      .split('\\')
      .all(|mask| names.next().is_some_and(|name| Wildcard::matches(name, mask)))
      && names.next().is_none()
  }
}
