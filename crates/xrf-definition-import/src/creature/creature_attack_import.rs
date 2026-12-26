use xrf_ltx::Section;

use crate::creature::attack_row::AttackRow;
use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definition::SharedDefinition;

/// How a monster's section attacks: the strikes its `attack_params` section lists, and its leap (`CControlJump::load`).
pub(crate) struct CreatureAttackImport;

impl CreatureAttackImport {
  pub(crate) const KIND: &'static str = "creature_attack";

  /// The key naming the section of strikes, which marks a section as a monster's.
  const STRIKES_KEY: &'static str = "attack_params";

  /// What the motions of strikes on the feet begin with; the rest are a class's own, such as a bloodsucker's drinking.
  const STANDING: &'static str = "stand_";

  /// What the motions of strikes on the run have in their names (`eAnimAttackRun`).
  const RUNNING: &'static str = "run";

  /// The motion each class that leaps strikes by in the air (`HitEntityInJump`): a dog's, a pseudodog's, a cat's, a
  /// chimera's and a giant's, and a snork's, which it strikes by on its feet too.
  const JUMP_MOTIONS: [&'static str; 5] = [
    "jump_ataka_02",
    "run_jamp_1",
    "jump_attack_2",
    "jump_attack_1",
    "stand_attack_2_1",
  ];

  /// Reads the attack of creature section `name`; `None` for one that is no monster's.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str, section: &Section) -> Option<SharedDefinition> {
    let rows_name: &str = section.get(Self::STRIKES_KEY)?.trim();
    let rows: &Section = sections.find_named(name, section, Self::STRIKES_KEY, "it does not attack")?;
    let mut attack: SharedDefinition = SharedDefinition::default();
    // In the order of their motions' names.
    let mut motions: Vec<&str> = rows
      .iter()
      .map(|(motion, _)| motion)
      .filter(|motion| motion.starts_with(Self::STANDING))
      .collect();
    let mut count: usize = 0;

    motions.sort_unstable();

    for motion in motions {
      if let Some(row) = Self::read_row(sections, rows_name, rows, motion) {
        count += 1;

        if motion.contains(Self::RUNNING) {
          attack.push("strikes", &format!("{count}.is_running"), true);
        }

        row.push_hit(&mut attack, "strikes", &format!("{count}.hit"));
        row.push_reach(&mut attack, "strikes", &format!("{count}.reach"));
      }
    }

    let jump_row: Option<AttackRow> = Self::JUMP_MOTIONS
      .into_iter()
      .find(|motion| rows.contains_key(motion))
      .and_then(|motion| Self::read_row(sections, rows_name, rows, motion));

    if let Some(row) = jump_row {
      Self::read_jump(sections, name, section, row, &mut attack);
    }

    Some(attack)
  }

  /// Returns the strike of `motion` in `rows`, named `name`; `None`, noted, for a row of anything else.
  fn read_row(sections: &mut CreatureSections<'_>, name: &str, rows: &Section, motion: &str) -> Option<AttackRow> {
    let row: Option<AttackRow> = rows.get(motion).and_then(AttackRow::parse);

    if row.is_none() {
      sections.note(name, motion, "is not eleven numbers, so it is left out");
    }

    row
  }

  /// Reads how creature section `name` leaps, striking by `row`; one with no `jump_delay` does not.
  fn read_jump(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
    row: AttackRow,
    attack: &mut SharedDefinition,
  ) {
    let Some(delay) = section
      .get("jump_delay")
      .and_then(|delay| delay.trim().parse::<u32>().ok())
    else {
      return;
    };
    let factor: f32 = sections.require(name, section, "jump_factor", 1.0);

    // Milliseconds become seconds.
    attack.push_unless("jump", "delay", delay as f32 / 1000.0, &0.0);

    if factor > 0.0 {
      attack.push_unless("jump", "speed_factor", factor, &1.0);
    }

    for (field, key) in [
      ("min_distance", "jump_min_distance"),
      ("max_distance", "jump_max_distance"),
      ("max_angle", "jump_max_angle"),
      ("strike_distance", "jump_hit_trace_range"),
    ] {
      attack.push("jump", field, sections.require(name, section, key, 0.0));
    }

    if let Some(height) = section.get_f32("jump_max_height") {
      attack.push("jump", "max_height", height);
    }

    row.push_hit(attack, "jump", "hit");
  }
}
