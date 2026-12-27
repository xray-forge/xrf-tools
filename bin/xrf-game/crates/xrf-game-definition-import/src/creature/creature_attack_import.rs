use xrf_game_behaviour::CreatureAttackDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};

use crate::creature::attack_row::AttackRow;
use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of a monster's attack: the strikes of its `attack_params` section, and its jump (`CControlJump::load`).
pub(crate) struct CreatureAttackImport;

impl CreatureAttackImport {
  /// Key naming the section of strikes, which only monsters have.
  const STRIKES_KEY: &'static str = "attack_params";

  /// Prefix of the strikes made on the feet. Other motions belong to one class, such as a bloodsucker's drinking.
  const STANDING: &'static str = "stand_";

  /// Part of a motion's name that marks a strike made on the run (`eAnimAttackRun`).
  const RUNNING: &'static str = "run";

  /// Motion each jumping class strikes with in the air (`HitEntityInJump`).
  ///
  /// In order: a dog, a pseudodog, a cat, a chimera and a giant, and a snork, which also strikes with it on its feet.
  const JUMP_MOTIONS: [&'static str; 5] = [
    "jump_ataka_02",
    "run_jamp_1",
    "jump_attack_2",
    "jump_attack_1",
    "stand_attack_2_1",
  ];

  /// Reads the attack of creature section `name`, or returns `None` when it is not a monster's.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
  ) -> Option<WrittenDefinition> {
    let rows_name: &str = section.get(Self::STRIKES_KEY)?.trim();
    let rows: ConfigSection<'_> = sections.find_named(name, section, Self::STRIKES_KEY, "it does not attack")?;
    let mut attack: DefinitionWriter = DefinitionWriter::new::<CreatureAttackDefinition>();
    // Sorted by motion name.
    let mut motions: Vec<&str> = rows
      .list_keys()
      .filter(|motion| motion.starts_with(Self::STANDING))
      .collect();
    let mut count: usize = 0;

    motions.sort_unstable();
    attack.start_part("strikes");

    for motion in motions {
      if let Some(row) = Self::read_row(sections, rows_name, rows, motion) {
        count += 1;

        attack.write(&format!("{count}.is_running"), motion.contains(Self::RUNNING));
        row.write_hit(&mut attack, &format!("{count}.hit"));
        row.write_reach(&mut attack, &format!("{count}.reach"));
      }
    }

    let jump_row: Option<AttackRow> = Self::JUMP_MOTIONS
      .into_iter()
      .find(|motion| rows.contains_key(motion))
      .and_then(|motion| Self::read_row(sections, rows_name, rows, motion));

    if let Some(row) = jump_row {
      Self::read_jump(sections, name, section, row, &mut attack);
    }

    Some(attack.finish())
  }

  /// Returns the strike of `motion` in `rows`, the section `name`, or `None` with a note when the row does not parse.
  fn read_row(
    sections: &mut CreatureSections<'_>,
    name: &str,
    rows: ConfigSection<'_>,
    motion: &str,
  ) -> Option<AttackRow> {
    let row: Option<AttackRow> = rows.get(motion).and_then(AttackRow::parse);

    if row.is_none() {
      sections.note(name, motion, "is not eleven numbers, so it is left out");
    }

    row
  }

  /// Reads the jump of creature section `name`, which strikes by `row`. A section without `jump_delay` has no jump.
  fn read_jump(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
    row: AttackRow,
    attack: &mut DefinitionWriter,
  ) {
    let Some(delay) = section
      .get("jump_delay")
      .and_then(|delay| delay.trim().parse::<u32>().ok())
    else {
      return;
    };
    let factor: f32 = sections.require(name, section, "jump_factor", 1.0);

    attack.start_part("jump");
    // The config gives milliseconds, the definition takes seconds.
    attack.write("delay", delay as f32 / 1000.0);
    attack.write("speed_factor", if factor > 0.0 { factor } else { 1.0 });

    for (field, key) in [
      ("min_distance", "jump_min_distance"),
      ("max_distance", "jump_max_distance"),
      ("max_angle", "jump_max_angle"),
      ("strike_distance", "jump_hit_trace_range"),
    ] {
      attack.write(field, sections.require(name, section, key, 0.0));
    }

    if let Some(height) = section.get_f32("jump_max_height") {
      attack.write("max_height", height);
    }

    row.write_hit(attack, "hit");
  }
}
