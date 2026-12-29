use xrf_game_config::{ConfigFile, ConfigIssues};

use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;

/// Creates the entities of sections that name a custom data file each.
fn entities(files: &[(&str, &str)]) -> GameEntities {
  GameEntities::new(files.iter().map(|(section, path)| {
    (
      String::from(*section),
      EntityDefinition {
        custom_data: Some(String::from(*path)),
        ..EntityDefinition::default()
      },
    )
  }))
}

#[test]
fn warns_once_of_a_custom_data_file_that_does_not_read() {
  let configs: TextConfigSource = TextConfigSource::new("", &[("misc\\kept.ltx", "[logic]\n")]);
  let mut issues: ConfigIssues = ConfigIssues::default();

  entities(&[
    ("noah", "misc\\lost.ltx"),
    ("noah.guard", "misc\\lost.ltx"),
    ("trader", "misc\\kept.ltx"),
  ])
  .check_custom_data(&configs, &mut issues);

  let messages: Vec<String> = issues.iter().map(ToString::to_string).collect();

  assert_eq!(messages.len(), 1, "{messages:?}");
  assert!(
    messages[0].starts_with("misc\\lost.ltx: is the custom data of [entity.noah], and does not read: "),
    "{messages:?}"
  );
}

#[test]
fn warns_of_a_section_without_an_entity_unless_an_item_or_a_creature() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[bread]\nclass = S_FOOD\n[noah]\nclass = AI_STL_S\n[door]\nclass = O_DSTR_S\n[tables]\nsize = 1\n",
  )
  .expect("the configs");

  assert_eq!(
    GameEntities::default()
      .check_sections(&system)
      .and_then(|issue| issue.section),
    Some(String::from("door"))
  );
  assert_eq!(entities(&[("door", "misc\\door.ltx")]).check_sections(&system), None);
}
