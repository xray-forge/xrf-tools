use xrf_game_config::ConfigIssues;
use xrf_game_objects::EntityName;

use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;

/// Creates entities that name a custom data file each.
fn entities(files: &[(&str, &str)]) -> GameEntities {
  GameEntities::new(files.iter().map(|(entity, path)| {
    (
      EntityName::new(entity),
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
