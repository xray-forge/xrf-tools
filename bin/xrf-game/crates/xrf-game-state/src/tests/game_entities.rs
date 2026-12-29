use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::EntityName;

use crate::fixtures::definition_fixtures::read_definitions;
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

#[test]
fn warns_of_the_sections_that_lack_an_entity_and_of_the_entities_that_lack_their_item_or_creature() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[bread]\nclass = S_FOOD\n[noah]\nclass = AI_STL_S\n[door]\nclass = O_DSTR_S\n[tables]\nsize = 1\n",
  )
  .expect("the configs");
  let list = |definitions: &str| -> Vec<String> {
    read_definitions(definitions)
      .entities
      .check_sections(&system)
      .iter()
      .map(ToString::to_string)
      .collect()
  };

  assert_eq!(
    list("[entity.door]\n"),
    [
      "system.ltx [bread]: has no entity definition, as 2 of the 3 entity sections have none, so their \
       objects do nothing"
    ]
  );
  assert_eq!(
    list("[entity.door]\n[entity.bread]\n[entity.noah]\n"),
    [
      "system.ltx [bread]: has no item definition, as 1 of the 1 item sections have none, so nobody takes \
       or uses them",
      "system.ltx [noah]: has no creature definition, as 1 of the 1 creature sections have none, so they \
       neither move, attack nor take harm",
    ]
  );
  assert!(
    list(
      "[entity.door]\n[entity.bread]\nitem = food\n[item.food]\ntype = consumable\nweight = 1\ncost = 1\n\
       [entity.noah]\ncreature = man\n[creature.man]\ntype = stalker\n"
    )
    .is_empty()
  );
}
