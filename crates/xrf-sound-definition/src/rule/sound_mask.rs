use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

/// Path of a sound under `sounds` without the extension, where `*` stands for any characters but a `\`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundMask {
  mask: XrayLogicalPath,
}

impl SoundMask {
  /// Character that stands for any others.
  pub(crate) const WILDCARD: char = '*';

  /// Creates a mask, which takes either slash and any case.
  ///
  /// # Errors
  ///
  /// Returns an error when `mask` is no path.
  pub fn new(mask: &str) -> XrfResult<Self> {
    Ok(Self {
      mask: XrayLogicalPath::new(mask)?,
    })
  }

  pub fn as_str(&self) -> &str {
    self.mask.as_str()
  }

  /// Returns whether the mask names one sound.
  pub fn is_exact(&self) -> bool {
    !self.as_str().contains(Self::WILDCARD)
  }

  /// Returns the number of characters that a sound has to have as written.
  pub(crate) fn count_literals(&self) -> usize {
    self.as_str().chars().filter(|it| *it != Self::WILDCARD).count()
  }

  /// Returns whether the mask fits the whole of `sound`, a normalized path.
  pub(crate) fn matches(&self, sound: &str) -> bool {
    let mut names = sound.split('\\');

    self
      .as_str()
      .split('\\')
      .all(|mask| names.next().is_some_and(|name| Self::matches_name(mask, name)))
      && names.next().is_none()
  }

  /// Returns whether `mask` fits `name`, neither with a `\`.
  fn matches_name(mask: &str, name: &str) -> bool {
    let Some((start, rest)) = mask.split_once(Self::WILDCARD) else {
      return mask == name;
    };
    let (middle, end): (&str, &str) = rest.rsplit_once(Self::WILDCARD).unwrap_or(("", rest));
    let Some(name) = name.strip_prefix(start).and_then(|name| name.strip_suffix(end)) else {
      return false;
    };

    // The first place that fits leaves the most for the parts after it.
    middle
      .split(Self::WILDCARD)
      .try_fold(name, |name, part| name.split_once(part).map(|(_, rest)| rest))
      .is_some()
  }
}
