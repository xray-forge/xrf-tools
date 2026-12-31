use xrf_collections::BTreeMap;
use xrf_text::Wildcard;

use crate::rules::name_masks::NameMasks;
use crate::rules::planned_rule::PlannedRule;
use crate::rules::planned_sound::PlannedSound;

/// Planner of rules with masks, which give one setting to alike sounds of many directories: `voices\*\*\fight\*`.
///
/// It opens a path part by part, in the order that needs the fewest rules. Every rule fills a part that the rules
/// before it left open, so its mask has more characters than theirs and wins over them.
pub(crate) struct MaskRulePlanner;

impl MaskRulePlanner {
  /// Largest number of open parts to plan for, since every order of them is tried.
  pub(crate) const MAX_OPEN_PARTS: usize = 5;

  /// Plans the rules of `sounds`, which are all that `pattern` fits and have the settings `inherited` without them.
  /// `None` in the pattern is an open part, any name.
  pub(crate) fn plan<'a>(
    sounds: &[&PlannedSound<'a>],
    pattern: &[Option<&'a str>],
    inherited: usize,
  ) -> Vec<PlannedRule> {
    if sounds.iter().all(|it| it.settings == inherited) {
      return Vec::new();
    }

    (0..pattern.len())
      .filter(|part| pattern[*part].is_none())
      .map(|part| Self::plan_part(sounds, pattern, part, inherited))
      .min_by_key(|it| PlannedRule::measure_cost(it))
      .unwrap_or_default()
  }

  /// Plans the rules as [`Self::plan`] does, filling the open `part` first.
  fn plan_part<'a>(
    sounds: &[&PlannedSound<'a>],
    pattern: &[Option<&'a str>],
    part: usize,
    inherited: usize,
  ) -> Vec<PlannedRule> {
    let groups: BTreeMap<&str, Vec<&PlannedSound<'a>>> = PlannedSound::group_by_part(sounds, part);
    let commonest: BTreeMap<&str, usize> = groups
      .iter()
      .map(|(name, sounds)| (*name, PlannedSound::find_commonest(sounds, inherited)))
      .collect();
    let mut different: Vec<usize> = Vec::new();

    for settings in commonest.values() {
      if *settings != inherited && !different.contains(settings) {
        different.push(*settings);
      }
    }

    let mut rules: Vec<PlannedRule> = different
      .into_iter()
      .map(|settings| {
        let (names, others): (Vec<&str>, Vec<&str>) = commonest.keys().partition(|it| commonest[*it] == settings);

        PlannedRule {
          paths: NameMasks::cover(&names, &others)
            .iter()
            .map(|it| Self::format_mask(pattern, part, it))
            .collect(),
          is_directory: false,
          settings,
          inherited,
        }
      })
      .collect();

    for (name, sounds) in &groups {
      let mut filled: Vec<Option<&str>> = pattern.to_vec();

      filled[part] = Some(name);
      rules.extend(Self::plan(sounds, &filled, commonest[name]));
    }

    rules
  }

  /// Returns the mask of `pattern` with `name` in its `part`.
  fn format_mask(pattern: &[Option<&str>], part: usize, name: &str) -> String {
    let any: String = String::from(Wildcard::ANY);

    pattern
      .iter()
      .enumerate()
      .map(|(index, it)| if index == part { name } else { it.unwrap_or(&any) })
      .collect::<Vec<&str>>()
      .join("\\")
  }
}
