use crate::table::relation_definitions::RelationDefinitions;
use crate::table::relation_source::RelationSource;
use crate::table::relation_table::RelationTable;
use crate::tests::fixtures::{SCALES, declare, load};

/// Two bases, those derived from them, and two that say little.
const FACTIONS: &str = "\
[faction.army]
others = -5000
from_others = -4000
regards = { army = 5000, scholar = 10 }

[faction.recruit]
derives_from = army
from_others = -6
regards = { rebel = 1 }

[faction.cadet]
derives_from = army

[faction.rebel]
regards = { army = -900, recruit = 2, rebel = 800 }

[faction.runner]
derives_from = rebel
others = 7

[faction.scholar]

[faction.trader]
from_others = 20
";

/// Returns how each of `pairs` regards the other, with the field that decides.
fn describe(table: &RelationTable, pairs: &[(&str, &str)]) -> Vec<String> {
  pairs
    .iter()
    .map(|(holder, target)| {
      let relation = table.find(holder, target).expect("a relation");

      format!(
        "{holder} {target} {} {}",
        relation.value,
        relation
          .source
          .describe("faction")
          .unwrap_or_else(|| String::from("none"))
      )
    })
    .collect()
}

#[test]
fn takes_the_holders_rules_then_its_bases_then_what_the_target_says_of_others() {
  assert_eq!(
    describe(
      &declare(&[FACTIONS]).factions,
      &[
        ("army", "scholar"),
        ("army", "rebel"),
        // Its own line comes before the `others` of its base.
        ("recruit", "rebel"),
        ("recruit", "scholar"),
        ("recruit", "trader"),
        // A line for the target comes before one for its base, which is for the target too.
        ("rebel", "recruit"),
        ("rebel", "cadet"),
        ("recruit", "runner"),
        // Its own `others` comes before a line of its base.
        ("runner", "army"),
        ("scholar", "army"),
        ("scholar", "recruit"),
        ("scholar", "cadet"),
        ("scholar", "trader"),
        ("scholar", "rebel"),
      ]
    ),
    [
      "army scholar 10 [faction.army] regards.scholar",
      "army rebel -5000 [faction.army] others",
      "recruit rebel 1 [faction.recruit] regards.rebel",
      "recruit scholar 10 [faction.army] regards.scholar",
      "recruit trader -5000 [faction.army] others",
      "rebel recruit 2 [faction.rebel] regards.recruit",
      "rebel cadet -900 [faction.rebel] regards.army",
      "recruit runner 1 [faction.recruit] regards.rebel",
      "runner army 7 [faction.runner] others",
      "scholar army -4000 [faction.army] from_others",
      "scholar recruit -6 [faction.recruit] from_others",
      "scholar cadet -4000 [faction.army] from_others",
      "scholar trader 20 [faction.trader] from_others",
      "scholar rebel 0 none",
    ]
  );
}

#[test]
fn keeps_defaults_from_a_faction_and_those_it_shares_a_base_with() {
  let silent: &str = "[faction.base]\nothers = -1\nfrom_others = -2\n\
    [faction.left]\nderives_from = base\nothers = -3\nfrom_others = -4\n\
    [faction.right]\nderives_from = base\n";
  let pairs: [(&str, &str); 5] = [
    ("base", "base"),
    ("left", "base"),
    ("base", "left"),
    ("left", "left"),
    ("left", "right"),
  ];

  assert_eq!(
    describe(&declare(&[silent]).factions, &pairs),
    [
      "base base 0 none",
      "left base 0 none",
      "base left 0 none",
      "left left 0 none",
      "left right 0 none"
    ]
  );
  assert_eq!(
    describe(
      &declare(&[silent, "![faction.base]\nregards.base = 9\n"]).factions,
      &pairs[3..]
    ),
    [
      "left left 9 [faction.base] regards.base",
      "left right 9 [faction.base] regards.base"
    ]
  );
}

#[test]
fn tells_a_default_from_a_line_for_the_pair() {
  let definitions: RelationDefinitions = declare(&[FACTIONS]);
  let is_default = |holder, target| {
    definitions
      .factions
      .find(holder, target)
      .expect("a relation")
      .source
      .is_default()
  };

  assert!(!is_default("army", "scholar"));
  assert!(is_default("army", "rebel"));
  assert!(is_default("scholar", "army"));
  assert!(is_default("scholar", "rebel"));
}

#[test]
fn lets_a_patch_change_or_remove_one_regard_or_replace_them_all() {
  let find = |patch: &str| {
    let definitions: RelationDefinitions = declare(&[FACTIONS, patch]);

    describe(&definitions.factions, &[("army", "army"), ("army", "scholar")])
  };

  assert_eq!(
    find("![faction.army]\nregards.scholar = 0\n"),
    [
      "army army 5000 [faction.army] regards.army",
      "army scholar 0 [faction.army] regards.scholar"
    ]
  );
  assert_eq!(
    find("![faction.army]\n!regards.scholar\n"),
    [
      "army army 5000 [faction.army] regards.army",
      "army scholar -5000 [faction.army] others"
    ]
  );
  assert_eq!(
    find("![faction.army]\nregards = { army = 1 }\n"),
    [
      "army army 1 [faction.army] regards.army",
      "army scholar -5000 [faction.army] others"
    ]
  );
}

#[test]
fn keeps_factions_and_species_of_one_name_apart() {
  let definitions: RelationDefinitions = declare(&[
    "[faction.zombie]\nregards.zombie = 5000\n[species.zombie]\nregards.dog = -1\n[species.dog]\nfrom_others = -2\n",
  ]);

  assert_eq!(definitions.factions.find("zombie", "dog"), None);
  assert_eq!(
    definitions.species.find("zombie", "dog").expect("a relation").source,
    RelationSource::Regards {
      name: "zombie",
      target: "dog",
    }
  );
  assert_eq!(
    definitions.species.find("zombie", "zombie").expect("a relation").value,
    0.0
  );
  assert_eq!(definitions.species.find_closest("zombi"), Some("zombie"));
}

#[test]
fn refuses_a_base_that_derives_and_a_name_that_nothing_declares() {
  let (_, issues) = load(&[
    SCALES,
    "[faction.a]\n[faction.b]\nderives_from = a\n[faction.c]\nderives_from = b\n[faction.d]\nderives_from = d\n\
     [faction.army]\nregards.arm = 1\n[species.a]\nregards.army = 1\n",
  ]);

  assert_eq!(
    issues,
    [
      "relations.ltx:5: failure: [faction.c] derives_from: is 'b', which derives from another itself: name one that \
       does not",
      "relations.ltx:7: failure: [faction.d] derives_from: is 'd', which derives from another itself: name one that \
       does not",
      "relations.ltx:9: failure: [faction.army] regards.arm: nothing declares [faction.arm]; did you mean 'army'?",
      "relations.ltx:11: failure: [species.a] regards.army: nothing declares [species.army]",
    ]
  );
}
