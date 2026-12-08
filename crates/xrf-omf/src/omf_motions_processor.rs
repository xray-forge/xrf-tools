use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_skeleton::{SkeletonMotion, SkeletonMotionFlag};

use crate::omf_file::OmfFile;

/// Editing operations over the motion set of an omf file.
pub struct OmfMotionsProcessor {}

impl OmfMotionsProcessor {
  /// Bit that makes a motion play once and stop rather than loop, `esmStopAtEnd`.
  pub const FLAG_PLAY_ONCE: u32 = SkeletonMotionFlag::StopAtEnd.mask();

  /// Keep only motions whose definition name is accepted by the predicate.
  pub fn retain_motions(file: &mut OmfFile, predicate: impl Fn(&str) -> bool) -> XrfResult<usize> {
    let renumber: bool = Self::has_ordinal_motion_ids(file);
    let count: usize = file.bank.motions.len();

    file.bank.motions.retain(|motion| predicate(motion.get_name()));

    if renumber {
      for (ordinal, motion) in file.bank.motions.iter_mut().enumerate() {
        motion.definition.motion = u16::try_from(ordinal)
          .map_err(|_| XrfError::invalid("Motions count exceeds the supported range after filtering"))?;
      }
    }

    Ok(count - file.bank.motions.len())
  }

  /// Rename motions using the provided old name to new name map.
  pub fn rename_motions(file: &mut OmfFile, renames: &HashMap<String, String>) -> XrfResult<usize> {
    Self::assert_introduced_names_are_unique(
      &file
        .bank
        .list_motion_names()
        .map(|name| match renames.get(name) {
          Some(renamed) => (renamed.as_str(), true),
          None => (name, false),
        })
        .collect::<Vec<_>>(),
    )?;

    let mut renamed_count: usize = 0;

    for motion in &mut file.bank.motions {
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

  /// Copy an existing motion under a new name, optionally forcing it to play once.
  pub fn duplicate_motion(file: &mut OmfFile, from: &str, to: &str, play_once: bool) -> XrfResult {
    let mut motion: SkeletonMotion = file
      .bank
      .find_motion(from)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("Motion '{from}' was not found in the omf file")))?;

    Self::assert_introduced_names_are_unique(
      &file
        .bank
        .list_motion_names()
        .map(|name| (name, false))
        .chain([(to, true)])
        .collect::<Vec<_>>(),
    )?;

    // The label follows the new name only where it still described the motion it was copied from.
    if !motion.has_diverging_label() {
      motion.payload.label = String::from(to);
    }

    motion.definition.name = String::from(to);

    if play_once {
      motion.definition.flags |= Self::FLAG_PLAY_ONCE;
    }

    if Self::has_ordinal_motion_ids(file) {
      motion.definition.motion = u16::try_from(file.bank.motions.len())
        .map_err(|_| XrfError::invalid("Motions count exceeds the supported range after duplication"))?;
    }

    file.bank.motions.push(motion);

    Ok(())
  }

  /// Whether every definition's `motion` id already equals its own ordinal.
  fn has_ordinal_motion_ids(file: &OmfFile) -> bool {
    file
      .bank
      .motions
      .iter()
      .enumerate()
      .all(|(ordinal, motion)| usize::from(motion.definition.motion) == ordinal)
  }

  /// Guard, ahead of any change, that every name an edit introduces is unique among the names it would leave, as the
  /// engine keys them.
  ///
  /// `motions_value::load` maps each definition by its lowercased name (`xr_strlwr`) and keeps the first it maps, so two
  /// names differing only in case leave the later one unreachable. A collision the bank already holds is left alone.
  fn assert_introduced_names_are_unique(names: &[(&str, bool)]) -> XrfResult {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for (name, _) in names {
      *counts.entry(name.to_ascii_lowercase()).or_default() += 1;
    }

    for (name, is_introduced) in names {
      if *is_introduced && counts[&name.to_ascii_lowercase()] > 1 {
        return Err(XrfError::invalid(format!(
          "Motion name '{name}' is duplicated ignoring case, as the engine keys motions, names must be unique within a file"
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
  use xrf_skeleton::{
    SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart,
  };

  use crate::omf_file::OmfFile;
  use crate::omf_motions_processor::OmfMotionsProcessor;

  /// Build a file whose motions are named after the provided list.
  fn new_named_mock(names: &[&str]) -> OmfFile {
    OmfFile {
      bank: SkeletonMotionBank {
        version: 4,
        parts: vec![SkeletonPart {
          name: String::from("default"),
          bones: vec![(String::from("bip01"), 0)],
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
      },
    }
  }

  /// Windows-1251 decoding of the bytes `92 3C D7`, the start of one real scrambled payload label.
  const SCRAMBLED_LABEL: &str = "\u{2019}<\u{0427}";

  /// Build a file that reproduces a third-party bank: payload labels that are not the motion names,
  /// and `motion` ids that are not ordinals. Both are preserved rather than normalised.
  fn new_divergent_mock(names: &[&str]) -> OmfFile {
    let mut file: OmfFile = new_named_mock(names);

    for (ordinal, motion) in file.bank.motions.iter_mut().enumerate() {
      motion.definition.motion = 50_000 + ordinal as u16;
      motion.payload.label = String::from(SCRAMBLED_LABEL);
    }

    file
  }

  #[test]
  fn test_retain_motions_filters_both_lists_and_reindexes() -> XrfResult {
    let mut file: OmfFile = new_named_mock(&["ak_74_draw", "aek_draw", "ak_74_idle", "akm_idle"]);

    assert_eq!(
      OmfMotionsProcessor::retain_motions(&mut file, |name| name.starts_with("ak_74_"))?,
      2
    );

    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["ak_74_draw", "ak_74_idle"]
    );
    assert_eq!(
      file
        .bank
        .motions
        .iter()
        .map(|it| it.payload.label.as_str())
        .collect::<Vec<_>>(),
      vec!["ak_74_draw", "ak_74_idle"],
      "Expect motion payloads to be filtered alongside definitions"
    );
    assert_eq!(
      file
        .bank
        .motions
        .iter()
        .map(|it| it.definition.motion)
        .collect::<Vec<_>>(),
      vec![0, 1],
      "Expect surviving definitions to be renumbered to their new ordinal"
    );

    Ok(())
  }

  #[test]
  fn test_retain_motions_keeps_payload_paired_with_definition() -> XrfResult {
    let mut file: OmfFile = new_named_mock(&["first", "second", "third"]);

    file.bank.motions[1].payload.keys = vec![42];

    OmfMotionsProcessor::retain_motions(&mut file, |name| name == "second")?;

    assert_eq!(
      file.bank.motions.first().expect("Retained motion").payload.keys,
      vec![42],
      "Expect the payload of the retained motion to survive, not the payload at index zero"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_updates_definitions_and_payloads() -> XrfResult {
    let mut file: OmfFile = new_named_mock(&["ak_74_draw", "ak_74_idle_move"]);

    let renames: HashMap<String, String> = HashMap::from([
      (String::from("ak_74_draw"), String::from("ak74_draw")),
      (String::from("ak_74_idle_move"), String::from("ak74_idle_moving")),
    ]);

    assert_eq!(OmfMotionsProcessor::rename_motions(&mut file, &renames)?, 2);

    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["ak74_draw", "ak74_idle_moving"]
    );
    assert_eq!(
      file
        .bank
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
    let mut file: OmfFile = new_named_mock(&["ak_74_draw", "ak_74_idle"]);

    let renames: HashMap<String, String> = HashMap::from([(String::from("ak_74_draw"), String::from("ak74_draw"))]);

    assert_eq!(OmfMotionsProcessor::rename_motions(&mut file, &renames)?, 1);
    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["ak74_draw", "ak_74_idle"]
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_rejects_duplicates() {
    let mut file: OmfFile = new_named_mock(&["first", "second"]);

    let renames: HashMap<String, String> = HashMap::from([(String::from("first"), String::from("second"))]);

    assert!(
      OmfMotionsProcessor::rename_motions(&mut file, &renames).is_err(),
      "Expect rename producing duplicate names to be rejected"
    );
  }

  #[test]
  fn test_duplicate_motion_copies_both_lists_and_points_at_its_own_payload() -> XrfResult {
    let mut file: OmfFile = new_named_mock(&["pm_idle", "pm_shoot"]);

    OmfMotionsProcessor::duplicate_motion(&mut file, "pm_idle", "pm_idle_bore", false)?;

    assert_eq!(file.bank.motions.len(), 3);
    assert_eq!(file.bank.motions[2].definition.name, "pm_idle_bore");
    assert_eq!(file.bank.motions[2].payload.label, "pm_idle_bore");
    // The copy must address its own new slot, not the ordinal it was cloned from.
    assert_eq!(file.bank.motions[2].definition.motion, 2);

    Ok(())
  }

  #[test]
  fn test_duplicate_motion_can_clear_looping() -> XrfResult {
    let mut file: OmfFile = new_named_mock(&["pm_idle"]);

    // Start from a looping motion, which is what a real idle is.
    file.bank.motions[0].definition.flags = 0;

    OmfMotionsProcessor::duplicate_motion(&mut file, "pm_idle", "pm_idle_bore", true)?;

    // Without this the engine never leaves the bore state, since it exits only on animation end.
    assert_ne!(
      file.bank.motions[1].definition.flags & OmfMotionsProcessor::FLAG_PLAY_ONCE,
      0
    );
    // The source keeps looping.
    assert_eq!(
      file.bank.motions[0].definition.flags & OmfMotionsProcessor::FLAG_PLAY_ONCE,
      0
    );

    Ok(())
  }

  #[test]
  fn test_duplicate_motion_rejects_an_unknown_source() {
    let mut file: OmfFile = new_named_mock(&["pm_idle"]);

    assert!(OmfMotionsProcessor::duplicate_motion(&mut file, "pm_missing", "pm_idle_bore", true).is_err());
  }

  #[test]
  fn test_duplicate_motion_rejects_a_name_already_present() {
    let mut file: OmfFile = new_named_mock(&["pm_idle", "pm_shoot"]);

    assert!(OmfMotionsProcessor::duplicate_motion(&mut file, "pm_idle", "pm_shoot", true).is_err());
  }

  #[test]
  fn refuses_a_rename_the_engine_would_key_onto_another_motion_and_changes_nothing() {
    // The engine lowercases names before mapping them, so `PM_Shoot` would hide behind `pm_shoot`.
    let mut file: OmfFile = new_named_mock(&["pm_idle", "pm_shoot"]);
    let renames: HashMap<String, String> = HashMap::from([(String::from("pm_idle"), String::from("PM_Shoot"))]);

    let error: String = OmfMotionsProcessor::rename_motions(&mut file, &renames)
      .expect_err("expect a case-only collision to be refused")
      .to_string();

    assert!(
      error.contains("'PM_Shoot' is duplicated ignoring case"),
      "Unexpected error: {error}"
    );
    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["pm_idle", "pm_shoot"]
    );
    assert_eq!(file.bank.motions[0].payload.label, "pm_idle");
  }

  #[test]
  fn refuses_a_copy_the_engine_would_key_onto_another_motion_and_changes_nothing() {
    let mut file: OmfFile = new_named_mock(&["pm_idle", "pm_shoot"]);

    assert!(OmfMotionsProcessor::duplicate_motion(&mut file, "pm_idle", "PM_SHOOT", true).is_err());
    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["pm_idle", "pm_shoot"]
    );
    assert_eq!(file.bank.motions.len(), 2);
  }

  #[test]
  fn edits_a_bank_already_holding_a_case_collision() -> XrfResult {
    // Refusing every edit of a third-party bank over a collision it shipped with would leave it uneditable.
    let mut file: OmfFile = new_named_mock(&["pm_idle", "PM_Idle", "pm_shoot"]);
    let renames: HashMap<String, String> = HashMap::from([(String::from("pm_shoot"), String::from("pm_fire"))]);

    assert_eq!(OmfMotionsProcessor::rename_motions(&mut file, &renames)?, 1);

    OmfMotionsProcessor::duplicate_motion(&mut file, "pm_fire", "pm_fire_once", true)?;

    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["pm_idle", "PM_Idle", "pm_fire", "pm_fire_once"]
    );

    Ok(())
  }

  #[test]
  fn test_retain_motions_preserves_non_ordinal_motion_ids() -> XrfResult {
    let mut file: OmfFile = new_divergent_mock(&["first", "second", "third"]);

    OmfMotionsProcessor::retain_motions(&mut file, |name| name != "second")?;

    assert_eq!(
      file
        .bank
        .motions
        .iter()
        .map(|it| it.definition.motion)
        .collect::<Vec<_>>(),
      vec![50_000, 50_002],
      "Expect ids that were never ordinals to survive filtering untouched"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_preserves_a_diverging_payload_label() -> XrfResult {
    let mut file: OmfFile = new_divergent_mock(&["first", "second"]);

    let renames: HashMap<String, String> = HashMap::from([(String::from("first"), String::from("primary"))]);

    assert_eq!(OmfMotionsProcessor::rename_motions(&mut file, &renames)?, 1);

    assert_eq!(
      file.bank.list_motion_names().collect::<Vec<&str>>(),
      vec!["primary", "second"]
    );
    assert_eq!(
      file.bank.motions[0].payload.label, SCRAMBLED_LABEL,
      "Expect a label that never named its motion to stay exactly as the file stored it"
    );

    Ok(())
  }

  #[test]
  fn test_rename_motions_leaves_labels_of_motions_it_did_not_rename() -> XrfResult {
    let mut file: OmfFile = new_named_mock(&["first", "second"]);

    // A stale label on a motion nobody asked to rename: an unrelated rename must not touch it.
    file.bank.motions[1].payload.label = String::from("second_old");

    let renames: HashMap<String, String> = HashMap::from([(String::from("first"), String::from("primary"))]);

    OmfMotionsProcessor::rename_motions(&mut file, &renames)?;

    assert_eq!(file.bank.motions[0].payload.label, "primary");
    assert_eq!(file.bank.motions[1].payload.label, "second_old");

    Ok(())
  }

  #[test]
  fn test_duplicate_motion_preserves_a_diverging_label_and_motion_id() -> XrfResult {
    let mut file: OmfFile = new_divergent_mock(&["pm_idle", "pm_shoot"]);

    OmfMotionsProcessor::duplicate_motion(&mut file, "pm_idle", "pm_idle_bore", false)?;

    assert_eq!(file.bank.motions[2].definition.name, "pm_idle_bore");
    assert_eq!(
      file.bank.motions[2].payload.label, SCRAMBLED_LABEL,
      "Expect the copy to carry the label it was cloned from, not a name we invented"
    );
    assert_eq!(
      file.bank.motions[2].definition.motion, 50_000,
      "Expect the cloned id to be preserved when the file never used ordinal ids"
    );

    Ok(())
  }
}
