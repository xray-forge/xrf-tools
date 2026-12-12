//! What a section makes a creature with: its visual, a trailing `.ogf` dropped, and its trader profile, `default` when
//! it names none.

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_objects::ObjectVisual;

use crate::character::simulation_creature::SimulationCreature;

/// Reads `[creature]` from `text`.
fn read(text: &str) -> SimulationCreature {
  let file: ConfigFile = ConfigFile::parse("system.ltx", text).expect("reads");
  let mut issues: ConfigIssues = ConfigIssues::default();

  file
    .read_section("creature", &mut issues)
    .map(|mut section| SimulationCreature::read(&mut section))
    .expect("the section reads")
}

#[test]
fn reads_a_sections_visual_and_profile() {
  assert_eq!(
    read("[creature]\nvisual = actors\\stalker_neutral\\stalker_neutral_1.ogf\ncharacter_profile = sim_stalker\n"),
    SimulationCreature {
      visual: ObjectVisual::of_name("actors\\stalker_neutral\\stalker_neutral_1"),
      profile: String::from("sim_stalker"),
    }
  );
}

#[test]
fn reads_the_default_profile_and_no_visual_where_a_section_names_neither() {
  assert_eq!(
    read("[creature]\n"),
    SimulationCreature {
      visual: None,
      profile: String::from("default"),
    }
  );
}
