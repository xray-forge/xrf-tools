use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::bank::{SkeletonMotion, SkeletonMotionBank};

/// Edits of a bank's motions, each definition and payload together, so an edited bank pairs as it read.
///
/// A payload label follows its motion's new name only where it matched the old one; `motion` fields are renumbered
/// only where every one already equals its ordinal; and an edit that would introduce a name the engine cannot reach is
/// refused before anything changes.
impl SkeletonMotionBank {
  /// Keeps the motions whose name `predicate` accepts, and answers how many it removed.
  ///
  /// # Errors
  ///
  /// Returns an error when a renumbered `motion` field outgrows a `u16`.
  pub fn retain_motions(&mut self, predicate: impl Fn(&str) -> bool) -> XrfResult<usize> {
    let renumber: bool = self.has_ordinal_motion_ids();
    let count: usize = self.motions.len();

    self.motions.retain(|motion| predicate(motion.get_name()));

    if renumber {
      for (ordinal, motion) in self.motions.iter_mut().enumerate() {
        motion.definition.motion = Self::narrow_motion_id(ordinal)?;
      }
    }

    Ok(count - self.motions.len())
  }

  /// Renames the motions `renames` maps from their name, and answers how many it renamed.
  ///
  /// # Errors
  ///
  /// Returns an error, renaming nothing, when a new name equals another motion's ignoring case.
  pub fn rename_motions(&mut self, renames: &HashMap<String, String>) -> XrfResult<usize> {
    Self::assert_introduced_names_are_unique(
      self
        .list_motion_names()
        .map(|name| renames.get(name).map_or(name, String::as_str)),
      self
        .list_motion_names()
        .filter_map(|name| renames.get(name).map(String::as_str)),
    )?;

    let mut renamed_count: usize = 0;

    for motion in &mut self.motions {
      let Some(renamed) = renames.get(motion.get_name()) else {
        continue;
      };

      if !motion.has_diverging_label() {
        motion.payload.label.clone_from(renamed);
      }

      motion.definition.name.clone_from(renamed);
      renamed_count += 1;
    }

    Ok(renamed_count)
  }

  /// Appends a copy of the motion named `from` under the name `to`, and answers the copy for its caller to adjust, such
  /// as setting [`crate::SkeletonMotionFlag::StopAtEnd`] so it plays once.
  ///
  /// # Errors
  ///
  /// Returns an error, copying nothing, when no motion is named `from`, `to` equals another motion's name ignoring case,
  /// or the copy's renumbered `motion` field outgrows a `u16`.
  pub fn duplicate_motion(&mut self, from: &str, to: &str) -> XrfResult<&mut SkeletonMotion> {
    let mut motion: SkeletonMotion = self
      .find_motion(from)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("Motion '{from}' was not found in the bank")))?;

    Self::assert_introduced_names_are_unique(self.list_motion_names().chain([to]), [to].into_iter())?;

    // The label follows the new name only where it still described the motion it was copied from.
    if !motion.has_diverging_label() {
      motion.payload.label = String::from(to);
    }

    motion.definition.name = String::from(to);

    if self.has_ordinal_motion_ids() {
      motion.definition.motion = Self::narrow_motion_id(self.motions.len())?;
    }

    self.motions.push(motion);

    Ok(self.motions.last_mut().expect("the copy was just appended"))
  }

  /// Whether every definition's `motion` field already equals its own ordinal.
  fn has_ordinal_motion_ids(&self) -> bool {
    self
      .motions
      .iter()
      .enumerate()
      .all(|(ordinal, motion)| usize::from(motion.definition.motion) == ordinal)
  }

  fn narrow_motion_id(ordinal: usize) -> XrfResult<u16> {
    u16::try_from(ordinal).map_err(|_| XrfError::invalid(format!("Motion ordinal {ordinal} outgrows a motion id")))
  }

  /// Guard, ahead of any change, that every name an edit introduces is unique among the names it would leave, as the
  /// engine keys them.
  ///
  /// `motions_value::load` maps each definition by its lowercased name (`xr_strlwr`) and keeps the first it maps, so two
  /// names differing only in case leave the later one unreachable. A collision the bank already holds is left alone.
  fn assert_introduced_names_are_unique<'a>(
    names: impl Iterator<Item = &'a str>,
    introduced: impl Iterator<Item = &'a str>,
  ) -> XrfResult {
    // Only introduced names are counted, so every name is lowercased into one buffer rather than allocated as a key.
    let introduced: Vec<&str> = introduced.collect();
    let mut counts: HashMap<String, usize> = introduced.iter().map(|name| (name.to_ascii_lowercase(), 0)).collect();
    let mut lowercased: String = String::new();

    for name in names {
      lowercased.clear();
      lowercased.push_str(name);
      lowercased.make_ascii_lowercase();

      if let Some(count) = counts.get_mut(lowercased.as_str()) {
        *count += 1;
      }
    }

    for name in introduced {
      if counts.get(&name.to_ascii_lowercase()).is_some_and(|count| *count > 1) {
        return Err(XrfError::invalid(format!(
          "Motion name '{name}' is duplicated ignoring case, as the engine keys motions, names must be unique within a bank"
        )));
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xrf_collections::HashMap;
  use xrf_error::XrfResult;

  use crate::SkeletonMotionFlag;
  use crate::bank::{SkeletonMotion, SkeletonMotionBank};
  use crate::motions::SkeletonMotionPayload;
  use crate::parameters::{SkeletonMotionDefinition, SkeletonPart, SkeletonPartBone};

  /// A bank whose motions are named after `names`, each labelled with its name and numbered by its ordinal.
  fn new_named_mock(names: &[&str]) -> SkeletonMotionBank {
    SkeletonMotionBank {
      version: 4,
      parts: vec![SkeletonPart {
        name: String::from("default"),
        bones: vec![SkeletonPartBone {
          name: String::from("bip01"),
          run: 0,
        }],
      }],
      motions: names
        .iter()
        .enumerate()
        .map(|(ordinal, name)| SkeletonMotion {
          definition: SkeletonMotionDefinition {
            name: String::from(*name),
            motion: ordinal as u16,
            ..SkeletonMotionDefinition::new_mock(Vec::new())
          },
          payload: SkeletonMotionPayload {
            label: String::from(*name),
            count: 1,
            keys: vec![0, 1, 2, 3],
          },
        })
        .collect(),
    }
  }

  /// Windows-1251 decoding of the bytes `92 3C D7`, the start of one real scrambled payload label.
  const SCRAMBLED_LABEL: &str = "\u{2019}<\u{0427}";

  /// A bank reproducing a third-party one: payload labels that are not the motion names,
  /// and `motion` ids that are not ordinals. Both are preserved rather than normalised.
  fn new_divergent_mock(names: &[&str]) -> SkeletonMotionBank {
    let mut bank: SkeletonMotionBank = new_named_mock(names);

    for (ordinal, motion) in bank.motions.iter_mut().enumerate() {
      motion.definition.motion = 50_000 + ordinal as u16;
      motion.payload.label = String::from(SCRAMBLED_LABEL);
    }

    bank
  }

  #[test]
  fn test_retain_motions_filters_both_lists_and_reindexes() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["ak_74_draw", "aek_draw", "ak_74_idle", "akm_idle"]);

    assert_eq!(bank.retain_motions(|name| name.starts_with("ak_74_"))?, 2);

    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["ak_74_draw", "ak_74_idle"]
    );
    assert_eq!(
      bank
        .motions
        .iter()
        .map(|it| it.payload.label.as_str())
        .collect::<Vec<_>>(),
      vec!["ak_74_draw", "ak_74_idle"],
      "Expect motion payloads to be filtered alongside definitions"
    );
    assert_eq!(
      bank.motions.iter().map(|it| it.definition.motion).collect::<Vec<_>>(),
      vec![0, 1],
      "Expect surviving definitions to be renumbered to their new ordinal"
    );

    Ok(())
  }

  #[test]
  fn test_retain_motions_keeps_payload_paired_with_definition() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["first", "second", "third"]);

    bank.motions[1].payload.keys = vec![42];

    bank.retain_motions(|name| name == "second")?;

    assert_eq!(
      bank.motions.first().expect("Retained motion").payload.keys,
      vec![42],
      "Expect the payload of the retained motion to survive, not the payload at index zero"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_updates_definitions_and_payloads() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["ak_74_draw", "ak_74_idle_move"]);

    let renames: HashMap<String, String> = HashMap::from([
      (String::from("ak_74_draw"), String::from("ak74_draw")),
      (String::from("ak_74_idle_move"), String::from("ak74_idle_moving")),
    ]);

    assert_eq!(bank.rename_motions(&renames)?, 2);

    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["ak74_draw", "ak74_idle_moving"]
    );
    assert_eq!(
      bank
        .motions
        .iter()
        .map(|it| it.payload.label.as_str())
        .collect::<Vec<_>>(),
      vec!["ak74_draw", "ak74_idle_moving"],
      "Expect a payload label that matched its motion name to follow the rename, which _DEBUG playback asserts"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_leaves_unmapped_names() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["ak_74_draw", "ak_74_idle"]);

    let renames: HashMap<String, String> = HashMap::from([(String::from("ak_74_draw"), String::from("ak74_draw"))]);

    assert_eq!(bank.rename_motions(&renames)?, 1);
    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["ak74_draw", "ak_74_idle"]
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_rejects_duplicates() {
    let mut bank: SkeletonMotionBank = new_named_mock(&["first", "second"]);

    let renames: HashMap<String, String> = HashMap::from([(String::from("first"), String::from("second"))]);

    assert!(
      bank.rename_motions(&renames).is_err(),
      "Expect rename producing duplicate names to be rejected"
    );
  }

  #[test]
  fn test_duplicate_motion_copies_both_lists_and_points_at_its_own_payload() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle", "pm_shoot"]);

    bank.duplicate_motion("pm_idle", "pm_idle_bore")?;

    assert_eq!(bank.motions.len(), 3);
    assert_eq!(bank.motions[2].definition.name, "pm_idle_bore");
    assert_eq!(bank.motions[2].payload.label, "pm_idle_bore");
    // The copy must address its own new slot, not the ordinal it was cloned from.
    assert_eq!(bank.motions[2].definition.motion, 2);

    Ok(())
  }

  #[test]
  fn test_duplicate_motion_can_clear_looping() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle"]);

    // Start from a looping motion, which is what a real idle is.
    bank.motions[0].definition.flags = 0;

    let copy: &mut SkeletonMotion = bank.duplicate_motion("pm_idle", "pm_idle_bore")?;

    copy.definition.flags |= SkeletonMotionFlag::StopAtEnd.mask();

    // Without this the engine never leaves the bore state, since it exits only on animation end.
    assert_ne!(
      bank.motions[1].definition.flags & SkeletonMotionFlag::StopAtEnd.mask(),
      0
    );
    // The source keeps looping.
    assert_eq!(
      bank.motions[0].definition.flags & SkeletonMotionFlag::StopAtEnd.mask(),
      0
    );

    Ok(())
  }

  #[test]
  fn test_duplicate_motion_rejects_an_unknown_source() {
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle"]);

    assert!(bank.duplicate_motion("pm_missing", "pm_idle_bore").is_err());
  }

  #[test]
  fn test_duplicate_motion_rejects_a_name_already_present() {
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle", "pm_shoot"]);

    assert!(bank.duplicate_motion("pm_idle", "pm_shoot").is_err());
  }

  #[test]
  fn refuses_a_rename_the_engine_would_key_onto_another_motion_and_changes_nothing() {
    // The engine lowercases names before mapping them, so `PM_Shoot` would hide behind `pm_shoot`.
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle", "pm_shoot"]);
    let renames: HashMap<String, String> = HashMap::from([(String::from("pm_idle"), String::from("PM_Shoot"))]);

    let error: String = bank
      .rename_motions(&renames)
      .expect_err("expect a case-only collision to be refused")
      .to_string();

    assert!(
      error.contains("'PM_Shoot' is duplicated ignoring case"),
      "Unexpected error: {error}"
    );
    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["pm_idle", "pm_shoot"]
    );
    assert_eq!(bank.motions[0].payload.label, "pm_idle");
  }

  #[test]
  fn refuses_a_copy_the_engine_would_key_onto_another_motion_and_changes_nothing() {
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle", "pm_shoot"]);

    assert!(bank.duplicate_motion("pm_idle", "PM_SHOOT").is_err());
    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["pm_idle", "pm_shoot"]
    );
    assert_eq!(bank.motions.len(), 2);
  }

  #[test]
  fn edits_a_bank_already_holding_a_case_collision() -> XrfResult {
    // Refusing every edit of a third-party bank over a collision it shipped with would leave it uneditable.
    let mut bank: SkeletonMotionBank = new_named_mock(&["pm_idle", "PM_Idle", "pm_shoot"]);
    let renames: HashMap<String, String> = HashMap::from([(String::from("pm_shoot"), String::from("pm_fire"))]);

    assert_eq!(bank.rename_motions(&renames)?, 1);

    bank.duplicate_motion("pm_fire", "pm_fire_once")?;

    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["pm_idle", "PM_Idle", "pm_fire", "pm_fire_once"]
    );

    Ok(())
  }

  #[test]
  fn test_retain_motions_preserves_non_ordinal_motion_ids() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_divergent_mock(&["first", "second", "third"]);

    bank.retain_motions(|name| name != "second")?;

    assert_eq!(
      bank.motions.iter().map(|it| it.definition.motion).collect::<Vec<_>>(),
      vec![50_000, 50_002],
      "Expect ids that were never ordinals to survive filtering untouched"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_preserves_a_diverging_payload_label() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_divergent_mock(&["first", "second"]);

    let renames: HashMap<String, String> = HashMap::from([(String::from("first"), String::from("primary"))]);

    assert_eq!(bank.rename_motions(&renames)?, 1);

    assert_eq!(
      bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["primary", "second"]
    );
    assert_eq!(
      bank.motions[0].payload.label, SCRAMBLED_LABEL,
      "Expect a label that never named its motion to stay exactly as the file stored it"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_leaves_labels_of_motions_it_did_not_rename() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_named_mock(&["first", "second"]);

    // A stale label on a motion nobody asked to rename: an unrelated rename must not touch it.
    bank.motions[1].payload.label = String::from("second_old");

    let renames: HashMap<String, String> = HashMap::from([(String::from("first"), String::from("primary"))]);

    bank.rename_motions(&renames)?;

    assert_eq!(bank.motions[0].payload.label, "primary");
    assert_eq!(bank.motions[1].payload.label, "second_old");

    Ok(())
  }

  #[test]
  fn test_duplicate_motion_preserves_a_diverging_label_and_motion_id() -> XrfResult {
    let mut bank: SkeletonMotionBank = new_divergent_mock(&["pm_idle", "pm_shoot"]);

    bank.duplicate_motion("pm_idle", "pm_idle_bore")?;

    assert_eq!(bank.motions[2].definition.name, "pm_idle_bore");
    assert_eq!(
      bank.motions[2].payload.label, SCRAMBLED_LABEL,
      "Expect the copy to carry the label it was cloned from, not a name we invented"
    );
    assert_eq!(
      bank.motions[2].definition.motion, 50_000,
      "Expect the cloned id to be preserved when the file never used ordinal ids"
    );

    Ok(())
  }
}
