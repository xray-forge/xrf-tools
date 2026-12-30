//! Slots of an owner, as the console reads and lists them.

use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_inventory::{SlotDefinition, WornShare};
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{STEP, player_id, state};

use crate::read::game_read::GameRead;
use crate::read::inventory::game_slots_read::GameSlotsRead;
use crate::read::inventory::game_slots_report::GameSlotsReport;

fn create_slot(takes: &[&str], fills_from: &[&str]) -> SlotDefinition {
  let refer = |names: &[&str]| {
    names
      .iter()
      .map(|name| DefinitionReference::parse(name).expect("a name"))
      .collect()
  };

  SlotDefinition {
    order: 10,
    takes: refer(takes),
    fills_from: refer(fills_from),
    is_drawn: false,
    is_kept_on_drop: false,
    worn_share: None,
  }
}

#[test]
fn lists_each_slot_with_its_places_and_what_it_does() {
  let report: GameSlotsReport = GameSlotsReport {
    owner: Some((982, String::from("actor"))),
    slots: vec![
      (
        String::from("sidearm"),
        1,
        SlotDefinition {
          is_drawn: true,
          is_kept_on_drop: true,
          ..create_slot(&["pistol", "rifle"], &["pistol"])
        },
      ),
      (
        String::from("suit"),
        1,
        SlotDefinition {
          worn_share: Some(WornShare::Full),
          ..create_slot(&["outfit"], &["outfit"])
        },
      ),
      (
        String::from("belt"),
        0,
        SlotDefinition {
          worn_share: Some(WornShare::Condition),
          ..create_slot(&["artefact"], &[])
        },
      ),
    ],
  };

  assert_eq!(
    report.describe(),
    Ok(vec![
      String::from("actor (982) has 3 slots"),
      String::from("sidearm  1  takes pistol, rifle  fills from pistol  drawn  kept on drop"),
      String::from("suit     1  takes outfit  fills from outfit  worn in full"),
      String::from("belt     0  takes artefact  worn by condition"),
    ])
  );
}

#[test]
fn tells_of_an_owner_without_slots_and_of_no_owner() {
  assert_eq!(
    GameSlotsReport {
      owner: Some((7, String::from("boar"))),
      slots: Vec::new(),
    }
    .describe(),
    Ok(vec![String::from(
      "boar (7) has no slots, so what it holds is in its pack"
    )])
  );
  assert!(GameSlotsReport::default().describe().is_err());
}

#[test]
fn reads_the_slots_an_owner_has_in_their_order_the_players_unless_told() {
  let stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state());
  let read = |owner: Option<u64>| GameSlotsRead { owner }.read(&stepper);
  let report: GameSlotsReport = read(None);

  assert_eq!(report.owner.as_ref().map(|(id, _)| *id), Some(player_id().get_raw()));
  assert_eq!(
    report
      .slots
      .iter()
      .map(|(name, places, _)| (name.as_str(), *places))
      .collect::<Vec<(&str, u32)>>(),
    [("sidearm", 1), ("belt", 0)],
    "none that it does not have"
  );
  assert_eq!(read(Some(player_id().get_raw())), report);
  assert_eq!(read(Some(u64::MAX)), GameSlotsReport::default());
}
