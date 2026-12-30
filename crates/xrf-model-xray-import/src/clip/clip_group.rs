use xrf_collections::BTreeMap;
use xrf_fs::HostFileName;

/// Motions of a bank that share a file, since an editor takes long to open hundreds of clips.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ClipGroup {
  /// Words the motions' names begin with, or `None` for a whole bank.
  pub(crate) name: Option<String>,
  /// Indices of the motions, ascending.
  pub(crate) motions: Vec<usize>,
}

impl ClipGroup {
  /// Motions a group may have before it is split by the next word of their names.
  const LIMIT: usize = 100;
  /// Motions a word must have for a group of its own.
  const LEAST: usize = 10;
  /// Bytes the words of a group's name may have. It also bounds how deep a bank is split.
  const NAME_LIMIT: usize = 64;
  /// Last word of a group that holds what no other of its level does. It alone may pass [`Self::LIMIT`].
  const REST: &'static str = "other";
  /// What stands between the words of a name.
  const SEPARATOR: char = '_';

  /// Splits the motions of a bank, given by their names, into groups.
  pub(crate) fn split(names: &[&str]) -> Vec<Self> {
    let motions: Vec<usize> = (0..names.len()).collect();

    if names.len() <= Self::LIMIT {
      return vec![Self { name: None, motions }];
    }

    let mut groups: Vec<Self> = Vec::new();

    Self::split_under("", motions, names, &mut groups);

    groups
  }

  /// Splits `motions`, whose names all begin with `words`, by the word after them.
  fn split_under(words: &str, motions: Vec<usize>, names: &[&str], groups: &mut Vec<Self>) {
    let mut kinds: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut rest: Vec<usize> = Vec::new();

    for motion in motions {
      match Self::read_word(names[motion], words) {
        Some(word) => kinds.entry(word).or_default().push(motion),
        None => rest.push(motion),
      }
    }

    for (word, motions) in kinds {
      let name: String = Self::join(words, &word);

      if motions.len() < Self::LEAST {
        rest.extend(motions);
      } else if motions.len() <= Self::LIMIT {
        groups.push(Self {
          name: Some(name),
          motions,
        });
      } else {
        Self::split_under(&name, motions, names, groups);
      }
    }

    if !rest.is_empty() {
      rest.sort_unstable();
      groups.push(Self {
        name: Some(Self::join(words, Self::REST)),
        motions: rest,
      });
    }
  }

  /// Returns the word of a motion's name after `words`, in lower case. It is `None` past the last, and for a word that
  /// is taken by the rest or makes no name of a file.
  fn read_word(name: &str, words: &str) -> Option<String> {
    let start: usize = if words.is_empty() { 0 } else { words.len() + 1 };
    let word: String = name.to_lowercase().get(start..)?.split(Self::SEPARATOR).next()?.into();
    let group: String = Self::join(words, &word);
    let is_plain: bool = !word.is_empty() && word.chars().all(|it| it.is_alphanumeric() || it == '-');

    (is_plain && word != Self::REST && group.len() <= Self::NAME_LIMIT && HostFileName::new(&group, "Group").is_ok())
      .then_some(word)
  }

  fn join(words: &str, word: &str) -> String {
    if words.is_empty() {
      word.to_owned()
    } else {
      format!("{words}{}{word}", Self::SEPARATOR)
    }
  }
}
