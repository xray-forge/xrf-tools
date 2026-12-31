use xrf_text::Wildcard;

/// Masks for the names of sounds or directories.
pub(crate) struct NameMasks;

impl NameMasks {
  /// Characters after which a word of a name starts.
  const SEPARATORS: [char; 4] = ['_', '-', '.', ' '];

  /// Returns the masks that fit all of `names`, which are sorted, and none of `others`. A name that shares no beginning
  /// with another is returned as it is.
  pub(crate) fn cover(names: &[&str], others: &[&str]) -> Vec<String> {
    let mut masks: Vec<String> = names
      .iter()
      .map(|name| {
        Self::list_beginnings(name)
          .find(|beginning| {
            names.iter().filter(|it| it.starts_with(beginning)).nth(1).is_some()
              && !others.iter().any(|it| it.starts_with(beginning))
          })
          .map_or_else(|| String::from(*name), |it| format!("{it}{}", Wildcard::ANY))
      })
      .collect();

    // Names with one beginning follow each other.
    masks.dedup();
    masks
  }

  /// Lists the beginnings of `name` that a mask may keep, the shortest first: those that end after a separator, and the
  /// one before a number at the end.
  fn list_beginnings(name: &str) -> impl Iterator<Item = &str> {
    let number: usize = name.trim_end_matches(|it: char| it.is_ascii_digit()).len();

    name
      .char_indices()
      .filter(move |(start, character)| {
        let end: usize = start + character.len_utf8();

        end < name.len() && (end == number || Self::SEPARATORS.contains(character))
      })
      .map(|(start, character)| &name[..start + character.len_utf8()])
  }

  /// Returns the words of `mask` without the `*` and the separator before it, empty for a mask of everything.
  pub(crate) fn strip(mask: &str) -> &str {
    let Some(beginning) = mask.strip_suffix(Wildcard::ANY) else {
      return mask;
    };
    let words: &str = beginning.trim_end_matches(Self::SEPARATORS);

    if words.is_empty() { beginning } else { words }
  }
}
