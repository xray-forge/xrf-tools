use std::time::Duration;

use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::inspector::devtools_inspector::DevtoolsInspector;
use crate::panel::inspector::devtools_inspector_panel::DevtoolsInspectorPanel;

fn paint(inspector: DevtoolsInspector) -> Vec<String> {
  let mut panel: DevtoolsInspectorPanel = DevtoolsInspectorPanel::default();
  let context: egui::Context = egui::Context::default();
  let input: egui::RawInput = egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 2000.0))),
    ..egui::RawInput::default()
  };

  *panel.get_inspector_mut() = inspector;

  let mut output: egui::FullOutput = context.run_ui(input, |ui| panel.show(ui));

  output.textures_delta.clear();
  output
    .shapes
    .into_iter()
    .filter_map(|clipped| match clipped.shape {
      egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
      _ => None,
    })
    .collect()
}

fn create_object() -> DevtoolsInspector {
  DevtoolsInspector {
    answer: Some(DevtoolsAnswerAge::Answered {
      age: Duration::from_millis(200),
    }),
    picked: Some(String::from("Picked 12 in slot 12")),
    absent: None,
    object: vec![String::from("12 zat_stalker: stalker, class AI_STL_S")],
    place: vec![String::from("at x 1.0 y 2.0 z 3.0")],
    relations: vec![String::from("held by nothing")],
    schedule: vec![String::from("a creature, under direct control")],
    concerns: vec![String::from("health 1.00")],
    health: vec![String::from("loses 0.50 of a hit's power as health")],
    hits: vec![String::from("tick 20, by 2: impact 0.250")],
    weapon: vec![String::from("attack: gun with ammo_ap")],
    projectile: vec![String::from("flying at 12.0 m/s, thrown by 0 actor")],
    fall: vec![String::from("falling at 5.0 m/s, turning at 2.0 rad/s")],
    effects: vec![String::from("drug_booster, 9.0 s left")],
    worn: vec![String::from("41 outfit: slot 7")],
    attributes: vec![String::from("satiety 0.800")],
    memory: vec![String::from("hit, 0.3 s ago: 40 actor, online")],
  }
}

#[test]
fn shows_how_fresh_it_is_what_the_pick_met_and_every_section_of_the_object_open() {
  let painted: Vec<String> = paint(create_object());

  for text in [
    "Answered 0.2 s ago",
    "Picked 12 in slot 12",
    "12 zat_stalker: stalker, class AI_STL_S",
    "at x 1.0 y 2.0 z 3.0",
    "held by nothing",
    "a creature, under direct control",
    "health 1.00",
    "loses 0.50 of a hit's power as health",
    "Hits",
    "tick 20, by 2: impact 0.250",
    "Weapon",
    "attack: gun with ammo_ap",
    "Projectile",
    "Fall",
    "flying at 12.0 m/s, thrown by 0 actor",
    "Effects",
    "drug_booster, 9.0 s left",
    "Worn",
    "41 outfit: slot 7",
    "Attributes",
    "satiety 0.800",
    "Memory",
    "hit, 0.3 s ago: 40 actor, online",
  ] {
    assert!(painted.iter().any(|painted| painted == text), "'{text}' in {painted:?}");
  }
}

#[test]
fn shows_no_memory_section_for_an_object_with_no_memory() {
  let painted: Vec<String> = paint(DevtoolsInspector {
    effects: Vec::new(),
    attributes: Vec::new(),
    memory: Vec::new(),
    ..create_object()
  });

  assert!(painted.iter().any(|painted| painted == "Health"), "{painted:?}");
  assert!(!painted.iter().any(|painted| painted == "Memory"), "{painted:?}");
}

#[test]
fn says_why_nothing_shows_and_no_section_while_nothing_is_inspected() {
  let painted: Vec<String> = paint(DevtoolsInspector {
    absent: Some(String::from("Nothing inspected yet")),
    ..DevtoolsInspector::default()
  });

  assert!(painted.iter().any(|painted| painted == "Nothing inspected yet"));
  assert!(!painted.iter().any(|painted| painted == "Object"), "{painted:?}");
  assert!(
    !painted.iter().any(|painted| painted.starts_with("Waiting")),
    "no read to wait for"
  );
}

#[test]
fn keeps_the_last_object_shown_under_the_word_that_it_is_gone() {
  let painted: Vec<String> = paint(DevtoolsInspector {
    absent: Some(String::from("Gone: the registry let id 12 go")),
    ..create_object()
  });

  assert!(
    painted
      .iter()
      .any(|painted| painted == "Gone: the registry let id 12 go")
  );
  assert!(
    painted
      .iter()
      .any(|painted| painted == "12 zat_stalker: stalker, class AI_STL_S")
  );
}
