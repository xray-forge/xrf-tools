use xrf_collections::BTreeMap;

use crate::rules::mask_rule_planner::MaskRulePlanner;
use crate::rules::planned_rule::PlannedRule;
use crate::rules::planned_sound::PlannedSound;

/// Planner of the rules for directories, and with [`MaskRulePlanner`] for what differs in them.
///
/// A directory gets the settings that most of its sounds have. What is below it then gets either rules for its own
/// directories or masks across them, whichever is shorter.
pub(crate) struct DirectoryRulePlanner;

impl DirectoryRulePlanner {
  /// Plans the rules of `sounds`, by the directory right under `sounds` that they are for, empty for the sounds in
  /// none. Without rules a sound has the settings `defaults`.
  pub(crate) fn plan<'a>(sounds: &[&PlannedSound<'a>], defaults: usize) -> BTreeMap<&'a str, Vec<PlannedRule>> {
    let (nested, direct): (Vec<&PlannedSound<'a>>, Vec<&PlannedSound<'a>>) =
      sounds.iter().partition(|it| it.parts.len() > 1);
    // No rule is for all of `sounds`, so what fits no directory has the defaults.
    let mut rules: BTreeMap<&str, Vec<PlannedRule>> =
      BTreeMap::from([("", MaskRulePlanner::plan(&direct, &[None], defaults))]);

    for (directory, sounds) in PlannedSound::group_by_part(&nested, 0) {
      rules.insert(directory, Self::plan_directory(&[directory], &sounds, defaults));
    }

    rules.retain(|_, it| !it.is_empty());
    rules
  }

  /// Plans the rules of the directory at `path`, whose `sounds` have the settings `inherited` without them.
  fn plan_directory<'a>(path: &[&'a str], sounds: &[&PlannedSound<'a>], inherited: usize) -> Vec<PlannedRule> {
    let settings: usize = PlannedSound::find_commonest(sounds, inherited);
    let (nested, direct): (Vec<&PlannedSound<'a>>, Vec<&PlannedSound<'a>>) =
      sounds.iter().partition(|it| it.parts.len() > path.len() + 1);
    let mut rules: Vec<PlannedRule> = Vec::new();

    if settings != inherited {
      rules.push(PlannedRule {
        paths: vec![path.join("\\")],
        is_directory: true,
        settings,
        inherited,
      });
    }

    rules.extend(Self::plan_masks(path, &direct, settings).unwrap_or_default());

    let by_directory: Vec<PlannedRule> = PlannedSound::group_by_part(&nested, path.len())
      .into_iter()
      .flat_map(|(name, sounds)| Self::plan_directory(&[path, &[name]].concat(), &sounds, settings))
      .collect();

    rules.extend(
      Self::plan_masks(path, &nested, settings)
        .filter(|it| PlannedRule::measure_cost(it) < PlannedRule::measure_cost(&by_directory))
        .unwrap_or(by_directory),
    );

    rules
  }

  /// Plans masks for `sounds` at any depth below the directory at `path`, `None` when one of them is too deep.
  fn plan_masks<'a>(path: &[&'a str], sounds: &[&PlannedSound<'a>], inherited: usize) -> Option<Vec<PlannedRule>> {
    let mut by_depth: BTreeMap<usize, Vec<&PlannedSound<'a>>> = BTreeMap::new();

    for sound in sounds {
      by_depth.entry(sound.parts.len()).or_default().push(sound);
    }

    // A `*` stands for no `\`, so a mask fits sounds of one depth.
    by_depth
      .into_iter()
      .map(|(depth, sounds)| {
        let mut pattern: Vec<Option<&str>> = path.iter().copied().map(Some).collect();

        pattern.resize(depth, None);

        (depth - path.len() <= MaskRulePlanner::MAX_OPEN_PARTS)
          .then(|| MaskRulePlanner::plan(&sounds, &pattern, inherited))
      })
      .collect::<Option<Vec<Vec<PlannedRule>>>>()
      .map(|it| it.concat())
  }
}
