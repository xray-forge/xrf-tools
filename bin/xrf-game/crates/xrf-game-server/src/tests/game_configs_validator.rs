//! Checks of a tree's configs and definition files without a game.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_state::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use xrf_job::testing::create_test_pool;
use xrf_report::{CheckReport, Finding, Report, Status};
use xrf_sound_definition::SoundDefinitions;
use xrf_testing::GeneratedTree;

use crate::host::game_definition_files::GameDefinitionFiles;
use crate::host::game_file_system::GameFileSystem;
use crate::validation::game_configs_validator::GameConfigsValidator;

const SYSTEM: &str = "\
#include \"items.ltx\"

[actor]:actor_base

[actor_hud_05]
visual = hands\\missing
";

const ITEMS: &str = "\
[actor_base]
disp_base = steady
";

fn validate(name: &str, files: &[(&str, &str)]) -> XrfResult<Report> {
  let root: PathBuf = GeneratedTree::fill(&format!("game/validator-{name}"), files).expect("the tree is written");

  let files: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");

  create_test_pool(2).install(|| GameConfigsValidator::validate(&files))
}

fn check<'a>(report: &'a Report, id: &str) -> &'a CheckReport {
  report
    .checks()
    .iter()
    .find(|check| check.id().as_str() == id)
    .expect("the check ran")
}

fn has(check: &CheckReport, subject: &str, message: &str) -> bool {
  check
    .findings()
    .iter()
    .any(|finding| finding.subject() == Some(subject) && finding.message().starts_with(message))
}

#[test]
fn places_each_issue_at_the_line_that_writes_the_value() {
  let report: Report = validate(
    "issues",
    &[
      ("configs/system.ltx", SYSTEM),
      ("configs/items.ltx", ITEMS),
      ("definitions/weapons.ltx", &format!("{RIFLE_DEFINITIONS}{RIFLE_HUD}")),
    ],
  )
  .expect("the configs are checked");
  let weapons: &CheckReport = check(&report, "weapons");

  assert_eq!(report.status(), Status::Failed);
  assert_eq!(check(&report, "configs").status(), Status::Passed);
  assert_eq!(weapons.status(), Status::Failed);
  // The parent writes the value; a key nothing writes is reported at the actor's own header.
  assert!(
    has(weapons, "configs\\items.ltx:2", "[actor] disp_base: "),
    "{weapons:?}"
  );
  assert!(
    has(weapons, "configs\\system.ltx:3", "[actor] disp_aim: "),
    "{weapons:?}"
  );
  assert!(
    has(weapons, "configs\\system.ltx:6", "[actor_hud_05] visual: "),
    "{weapons:?}"
  );
}

#[test]
fn reports_configs_that_do_not_resolve_as_one_failure() {
  let report: Report =
    validate("unresolved", &[("configs/system.ltx", "[a]:missing\n")]).expect("the configs are checked");
  let failures: Vec<&Finding> = report
    .checks()
    .iter()
    .flat_map(CheckReport::findings)
    .filter(|finding| finding.is_failure())
    .collect();

  assert_eq!(report.status(), Status::Failed);
  assert_eq!(failures.len(), 1, "{failures:?}");
}

#[test]
fn names_the_included_file_a_syntax_error_is_in() {
  let report: Report = validate(
    "unclosed",
    &[
      ("configs/system.ltx", "#include \"items.ltx\"\n"),
      ("configs/items.ltx", "\n[wpn_ak74\n"),
    ],
  )
  .expect("the configs are checked");
  let message: &str = report.checks()[0].findings()[0].message();

  assert!(message.contains("2:1"), "{message}");
  assert!(message.ends_with("(configs\\items.ltx)"), "{message}");
}

/// A definition of an unread kind, a patch of an undeclared one, and a file that holds no definitions.
const DEFINITIONS: [(&str, &str); 3] = [
  ("definitions/ai/base.ltx", "[schedule.patrol]\nsteps = 4\n"),
  ("definitions/weapons.ltx", "\n![weapon.wpn_ak47]\ngun.fire.rate = 600\n"),
  ("definitions/notes.txt", "[no definition"),
];

#[test]
fn checks_the_definition_files_whether_or_not_the_configs_resolve() {
  for system in ["[a]:missing\n", ""] {
    let report: Report = validate(
      "definitions",
      &[&[("configs/system.ltx", system)], DEFINITIONS.as_slice()].concat(),
    )
    .expect("the definitions are checked");
    let definitions: &CheckReport = check(&report, "definitions");

    assert_eq!(check(&report, "models").status(), Status::Passed);
    assert_eq!(definitions.status(), Status::Failed);
    assert_eq!(definitions.findings().len(), 2, "{definitions:?}");
    assert!(
      has(
        definitions,
        "definitions\\weapons.ltx:2",
        "[weapon.wpn_ak47]: patches nothing"
      ),
      "{definitions:?}"
    );
    assert!(
      has(
        definitions,
        "definitions\\ai\\base.ltx:1",
        "[schedule.patrol]: nothing reads"
      ),
      "{definitions:?}"
    );
  }
}

#[test]
fn warns_of_a_section_without_an_entity_or_its_item_at_its_header() {
  let configs: (&str, &str) = ("configs/system.ltx", "[actor]\n[medkit]\nclass = II_FOOD\n");
  let undefined: Report = validate("undefined", &[configs]).expect("the tree is checked");
  let misspelt: Report =
    validate("misspelt", &[configs, ("definitions/items.ltx", "[entity.medkti]\n")]).expect("the tree is checked");
  let bare: Report =
    validate("bare", &[configs, ("definitions/items.ltx", "[entity.medkit]\n")]).expect("the tree is checked");
  let defined: Report = validate(
    "defined",
    &[
      configs,
      (
        "definitions/items.ltx",
        "[entity.medkit]\nitem = medkit\n[item.medkit]\ntype = consumable\nweight = 1\ncost = 1\n",
      ),
    ],
  )
  .expect("the tree is checked");

  for report in [&undefined, &misspelt] {
    let sections: &CheckReport = check(report, "xray sections");

    assert_eq!(sections.status(), Status::Passed);
    assert!(
      has(sections, "configs\\system.ltx:2", "[medkit]: has no entity definition"),
      "{sections:?}"
    );
  }

  assert!(has(
    check(&bare, "xray sections"),
    "configs\\system.ltx:2",
    "[medkit]: has no item definition"
  ));
  assert!(check(&defined, "xray sections").findings().is_empty());
}

#[test]
fn warns_of_a_character_that_names_no_declared_faction() {
  let characters: [(&str, &str); 2] = [
    (
      "configs/system.ltx",
      "[profiles]\nfiles =\nspecific_characters_files = people\n",
    ),
    (
      "configs/gameplay/people.xml",
      "<xml><specific_character id=\"guard\"><community>dolg</community></specific_character>\
       <specific_character id=\"stray\"><community>renegade</community></specific_character>\
       <specific_character id=\"nobody\"></specific_character></xml>",
    ),
  ];
  let definitions: (&str, &str) = (
    "definitions/factions.ltx",
    "[relation_scale.faction]\nlevels.neutral.attitude = neutral\n[faction.dolg]\n",
  );
  let without: Report = validate("no-factions", &characters).expect("the tree is checked");
  let report: Report =
    validate("factions", &[characters.as_slice(), &[definitions]].concat()).expect("the tree is checked");

  let refused: Report = validate(
    "refused-faction",
    &[
      characters.as_slice(),
      &[
        definitions,
        ("definitions/more.ltx", "![faction.dolg]\nregards.dolg = many\n"),
      ],
    ]
    .concat(),
  )
  .expect("the tree is checked");

  assert!(check(&without, "factions").findings().is_empty());
  assert_eq!(check(&refused, "definitions").status(), Status::Failed);
  assert!(check(&refused, "factions").findings().is_empty());

  let factions: &CheckReport = check(&report, "factions");

  assert_eq!(factions.status(), Status::Passed);
  assert_eq!(factions.findings().len(), 2, "{factions:?}");

  for message in [
    "the character 'stray' is of 'renegade' and gets no faction: nothing declares [faction.renegade]",
    "the character 'nobody' names no community",
  ] {
    assert!(has(factions, "configs\\gameplay\\people.xml", message), "{factions:?}");
  }
}

#[test]
fn a_game_does_not_start_on_definitions_with_errors() {
  let load = |name: &str, files: &[(&str, &str)]| {
    let root: PathBuf = GeneratedTree::fill(&format!("game/definitions-{name}"), files).expect("the tree is written");

    GameDefinitionFiles::read(
      &GameFileSystem::mount(&root).expect("the tree mounts"),
      None,
      &SoundDefinitions::default(),
    )?
    .into_definitions()
  };
  let refusal: String = load("refused", &DEFINITIONS)
    .expect_err("the patch is refused")
    .to_string();

  assert!(
    refusal.contains("definitions\\weapons.ltx:2: failure: [weapon.wpn_ak47]"),
    "{refusal}"
  );
  assert!(
    !refusal.contains("schedule.patrol"),
    "a warning refuses nothing: {refusal}"
  );
  assert!(load("warned", &DEFINITIONS[..1]).is_ok());
  assert!(load("none", &[("configs/system.ltx", "")]).is_ok());
}

#[test]
fn refuses_a_tree_with_no_system_config() {
  assert!(validate("empty", &[("configs/other.ltx", "")]).is_err());
}

#[test]
fn reports_a_world_whose_level_graph_does_not_read_and_skips_a_tree_without_levels() {
  let configs: (&str, &str) = ("configs/system.ltx", "");
  let level: (&str, &str) = ("definitions/levels/shore.ltx", "[level.shore]\n");
  let without: Report = validate("no-level", &[configs]).expect("the tree is checked");
  let missing: Report = validate("no-graph", &[configs, level]).expect("the tree is checked");
  let broken: Report = validate(
    "broken-graph",
    &[configs, level, ("definitions/levels/shore.graph", "no graph")],
  )
  .expect("the tree is checked");

  assert_eq!(check(&without, "world").status(), Status::Skipped);

  for (report, reason) in [
    (&missing, "definitions\\levels\\shore.graph"),
    (
      &broken,
      "the level graph definitions\\levels\\shore.graph does not read: ",
    ),
  ] {
    let world: &CheckReport = check(report, "world");

    assert_eq!(world.status(), Status::Failed);
    assert!(world.findings()[0].message().contains(reason), "{world:?}");
  }
}

#[test]
fn reports_the_definitions_of_every_level_and_of_a_level_that_nothing_declares() {
  const WALK: &str = "[patrol.shore.walk]\npoints.1.position = 0, 0, 0\n";

  let report: Report = validate(
    "level-definitions",
    &[
      ("configs/system.ltx", ""),
      ("definitions/levels/hilltop.ltx", "[level.hilltop]\n"),
      ("definitions/levels/hilltop/patrols.ltx", WALK),
      ("definitions/levels/shore.ltx", "[level.shore]\noffset = far\n"),
      ("definitions/levels/shore/camps/mine.ltx", "[patrol.shore.empty]\n"),
      ("definitions/levels/shore/patrols.ltx", WALK),
      ("definitions/levels/shoer/patrols.ltx", WALK),
      ("definitions/patrols/shore.ltx", WALK),
    ],
  )
  .expect("the tree is checked");
  let definitions: &CheckReport = check(&report, "definitions");
  let mut lines: Vec<&str> = definitions.findings().iter().filter_map(Finding::subject).collect();

  lines.sort_unstable();

  assert_eq!(
    lines,
    [
      "definitions\\levels\\hilltop\\patrols.ltx:1",
      "definitions\\levels\\shore.ltx:2",
      "definitions\\levels\\shore\\camps\\mine.ltx:1",
      "definitions\\patrols\\shore.ltx:1",
    ],
    "{definitions:?}"
  );

  let unread: Vec<&str> = definitions
    .findings()
    .iter()
    .filter(|finding| finding.subject().is_none())
    .map(Finding::message)
    .collect();

  assert_eq!(
    unread,
    ["definitions\\levels\\shoer is left out: no definition declares the level 'shoer'; did you mean 'shore'?"]
  );
}

#[test]
fn reports_the_definitions_of_models() {
  let report: Report = validate(
    "models",
    &[
      ("configs/system.ltx", ""),
      (
        "definitions/models/weapons/ak74.ltx",
        "[model.weapons.ak74]\nsource = models\\weapons\\ak74.glb\n\n[model.weapons.ak74u]\n",
      ),
    ],
  )
  .expect("the tree is checked");
  let definitions: &CheckReport = check(&report, "definitions");

  assert_eq!(definitions.findings().len(), 1, "{definitions:?}");
  assert!(
    has(
      definitions,
      "definitions\\models\\weapons\\ak74.ltx:4",
      "[model.weapons.ak74u]"
    ),
    "{definitions:?}"
  );
}

#[test]
fn warns_of_a_model_without_a_file_where_a_definition_names_it() {
  let report: Report = validate(
    "named-models",
    &[
      ("configs/system.ltx", ""),
      (
        "definitions/items/props.ltx",
        "[item.plank]\nvisual = props\\plank\n\n[item.crate]\nvisual = props\\crate\n\n\
         [item.box]\nvisual = props\\plank.glb\n\n[item.board]\nvisual = \"props\\plank\"\n\n\
         [item.lost]\nvisual = props\\lost\n",
      ),
      (
        "definitions/models/lost.ltx",
        "[model.props.lost]\nsource = models\\props\\gone.glb\n",
      ),
      (
        "definitions/weapons/guns.ltx",
        "[weapon_hud.gun]\nvisual = guns\\gun.ogf\n",
      ),
      ("definitions/levels/hilltop.ltx", "[level.hilltop]\n"),
      ("definitions/levels/shore.ltx", "[level.shore]\n"),
      (
        "definitions/levels/shore/doors.ltx",
        "[placement.shore.door]\nvisual = door\n",
      ),
      (
        "definitions/placements/doors.ltx",
        "[placement.hilltop.door]\nvisual = door\n",
      ),
      ("levels/shore/door.ogf", ""),
      ("meshes/guns/gun.ogf", ""),
      ("models/props/plank.glb", ""),
    ],
  )
  .expect("the tree is checked");
  let models: &CheckReport = check(&report, "models");

  assert_eq!(models.status(), Status::Passed);
  assert_eq!(models.findings().len(), 4, "{models:?}");
  assert!(
    has(
      models,
      "definitions\\items\\props.ltx:14",
      "[item.lost] visual: 'props\\lost' is drawn as a box, since its definition names models\\props\\gone.glb"
    ),
    "{models:?}"
  );
  assert!(
    has(
      models,
      "definitions\\items\\props.ltx:5",
      "[item.crate] visual: 'props\\crate' has no file under models or meshes, so nothing is drawn"
    ),
    "{models:?}"
  );
  assert!(
    has(
      models,
      "definitions\\placements\\doors.ltx:2",
      "[placement.hilltop.door] visual: 'door' has no file under models or meshes, nor beside the level 'hilltop'"
    ),
    "{models:?}"
  );
  assert!(
    models
      .findings()
      .iter()
      .any(|finding| finding.message().ends_with("did you mean 'props\\plank'?")),
    "{models:?}"
  );
}

#[test]
fn reports_the_settings_of_sounds() {
  let report: Report = validate(
    "sounds",
    &[
      ("configs/system.ltx", ""),
      (
        "definitions/sounds/presets.ltx",
        "[sound_preset.gunshot]\nmin_distance = 5\n",
      ),
      (
        "definitions/sounds/weapons/ak74.ltx",
        "[sound_rule.ak74]\ndirectory = weapons\\ak74\npreset = gunshot\n\n[sound_rule.draw]\nvolume = 0.5\n",
      ),
    ],
  )
  .expect("the tree is checked");
  let definitions: &CheckReport = check(&report, "definitions");

  assert_eq!(definitions.findings().len(), 1, "{definitions:?}");
  assert!(
    has(
      definitions,
      "definitions\\sounds\\weapons\\ak74.ltx:5",
      "[sound_rule.draw]: is for no sound"
    ),
    "{definitions:?}"
  );
}
