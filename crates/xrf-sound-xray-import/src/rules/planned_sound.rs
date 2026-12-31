use xrf_collections::BTreeMap;

/// Sound that rules are planned for.
#[derive(Clone, Debug)]
pub(crate) struct PlannedSound<'a> {
  /// Directories of the sound's path, and its name last.
  pub(crate) parts: Vec<&'a str>,
  /// Index of its settings among the different ones of the tree.
  pub(crate) settings: usize,
}

impl<'a> PlannedSound<'a> {
  /// Finds the settings that most of `sounds` have: `inherited` when no others are more common, else those of the
  /// lowest index.
  pub(crate) fn find_commonest(sounds: &[&Self], inherited: usize) -> usize {
    let mut counts: BTreeMap<usize, usize> = BTreeMap::from([(inherited, 0)]);

    for sound in sounds {
      *counts.entry(sound.settings).or_default() += 1;
    }

    let mut commonest: usize = inherited;

    for (settings, count) in &counts {
      if *count > counts[&commonest] {
        commonest = *settings;
      }
    }

    commonest
  }

  /// Groups `sounds` by the part of their paths at `index`, which each of them has.
  pub(crate) fn group_by_part<'s>(sounds: &[&'s Self], index: usize) -> BTreeMap<&'a str, Vec<&'s Self>> {
    let mut groups: BTreeMap<&'a str, Vec<&'s Self>> = BTreeMap::new();

    for sound in sounds {
      groups.entry(sound.parts[index]).or_default().push(sound);
    }

    groups
  }
}
