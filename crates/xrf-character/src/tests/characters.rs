use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_ltx::Ltx;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch};

use crate::character_finding::CharacterFinding;
use crate::character_finding_kind::CharacterFindingKind;
use crate::character_listed_files::CharacterListedFiles;
use crate::character_range::CharacterRange;
use crate::characters::Characters;
use crate::specific_character::SpecificCharacter;

const PREFIX: &str = r"configs\gameplay";

/// Shared part as the extended tree writes it under `gameplay\profiles`.
const STALKER_PART: &str = "<class>sim_default_stalker_0</class>\r\n<community>Stalker</community>\r\n<rank min=\"500\" \
                            max=\"3000\" />\r\n<reputation min=\"-500\" max=\"600\" />\r\n";

const CHARACTERS: &str = r#"<?xml version="1.0" encoding="windows-1251"?>
<xml>
  <specific_character id="sim_default_stalker_0_default_0" team_default="1">
#include "gameplay\profiles\character_desc_stalker_0.xml"
    <visual>actors\stalker_neutral\stalker_neutral_1</visual>
  </specific_character>
  <specific_character id="zat_story" no_random="1">
    <class>zat_story</class>
    <community>stalker</community>
    <rank>2300</rank>
    <reputation max="-600" min="600"/>
    <supplies>
      [spawn] \n
      wpn_pm = 1 \n
    </supplies>
  </specific_character>
</xml>
"#;

const PROFILES: &str = r#"<xml>
  <character id="sim_default_stalker_0"><class>sim_default_stalker_0</class></character>
  <character id="ranked"><class>novice</class><rank min="30" max="10"/><reputation>-5</reputation></character>
  <character id="pinned"><specific_character>zat_story</specific_character></character>
</xml>
"#;

/// Lays out a gameplay directory with the shared part and `files`, and returns its root.
fn lay_out(name: &str, files: &[(&str, &str)]) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("character/{name}"))?;
  let gameplay: PathBuf = root.join("configs").join("gameplay");

  xrf_fs::create_dir_all(gameplay.join("profiles"))?;
  xrf_fs::write(
    gameplay.join("profiles").join("character_desc_stalker_0.xml"),
    STALKER_PART,
  )?;

  for (file, content) in files {
    xrf_fs::write(gameplay.join(file), content)?;
  }

  Ok(root)
}

fn open(root: &Path) -> XrfResult<XraySearch> {
  XrayRoots::one(root.to_path_buf(), XrayMountMode::Directory)
    .to_search_plan()?
    .open()
}

/// Lays out a gameplay directory under its own root and reads the listed files from it.
fn read_listed(
  name: &str,
  files: &[(&str, &str)],
  listed: &CharacterListedFiles,
) -> XrfResult<(Characters, Vec<CharacterFinding>)> {
  let root: PathBuf = lay_out(name, files)?;
  let mut characters: Characters = Characters::default();
  let findings: Vec<CharacterFinding> = characters.read_listed(&open(&root)?, PREFIX, listed);

  xrf_fs::remove_dir_all(root)?;

  Ok((characters, findings))
}

fn listed(characters: &[&str], profiles: &[&str]) -> CharacterListedFiles {
  CharacterListedFiles {
    characters: characters.iter().map(|name| (*name).to_owned()).collect(),
    profiles: profiles.iter().map(|name| (*name).to_owned()).collect(),
  }
}

fn read_shipped(name: &str) -> XrfResult<Characters> {
  let (characters, findings): (Characters, Vec<CharacterFinding>) = read_listed(
    name,
    &[
      ("character_desc_general.xml", CHARACTERS),
      ("npc_profile.xml", PROFILES),
    ],
    &listed(&["character_desc_general"], &["npc_profile"]),
  )?;

  assert!(findings.is_empty(), "{findings:?}");

  Ok(characters)
}

#[test]
fn reads_a_character_s_look_community_rank_and_reputation_through_its_shared_part() -> XrfResult {
  let characters: Characters = read_shipped("shared_part")?;
  let stalker: &SpecificCharacter = characters
    .find_character("sim_default_stalker_0_default_0")
    .expect("Expected the character to be read");

  assert_eq!(stalker.get_class(), Some("sim_default_stalker_0"));
  assert_eq!(stalker.get_community(), Some("stalker"));
  assert_eq!(stalker.get_visual(), Some(r"actors\stalker_neutral\stalker_neutral_1"));
  assert_eq!(stalker.get_rank(), Some(CharacterRange { min: 500, max: 3000 }));
  assert_eq!(stalker.get_reputation(), Some(CharacterRange { min: -500, max: 600 }));
  assert!(stalker.is_random());
  assert!(stalker.is_team_default());

  Ok(())
}

#[test]
fn reads_one_value_as_a_single_range_and_orders_a_reversed_one() -> XrfResult {
  let characters: Characters = read_shipped("ranges")?;
  let story: &SpecificCharacter = characters
    .find_character("zat_story")
    .expect("Expected the character to be read");

  assert_eq!(story.get_rank(), Some(CharacterRange { min: 2300, max: 2300 }));
  assert!(story.get_rank().is_some_and(|rank| rank.is_single()));
  assert_eq!(story.get_reputation(), Some(CharacterRange { min: -600, max: 600 }));
  assert_eq!(story.get_visual(), None);
  assert!(!story.is_random());

  Ok(())
}

#[test]
fn reads_supplies_with_their_written_line_breaks_turned_into_real_ones() -> XrfResult {
  let characters: Characters = read_shipped("supplies")?;
  let supplies = |id: &str| -> Option<String> {
    characters
      .find_character(id)
      .expect("Expected the character to be read")
      .get_supplies()
      .map(String::from)
  };
  let story: String = supplies("zat_story").expect("Expected supplies");

  assert!(story.starts_with("[spawn] \n"), "{story:?}");
  assert!(story.contains("wpn_pm = 1 \n"), "{story:?}");
  assert!(!story.contains("\\n"));
  assert_eq!(supplies("sim_default_stalker_0_default_0"), None);

  Ok(())
}

#[test]
fn reads_a_profile_s_rank_and_reputation_or_none() -> XrfResult {
  let characters: Characters = read_shipped("profiles")?;
  let profile = |id: &str| characters.find_profile(id).expect("Expected the profile to be read");

  assert_eq!(profile("ranked").get_rank(), Some(CharacterRange { min: 10, max: 30 }));
  assert_eq!(
    profile("ranked").get_reputation(),
    Some(CharacterRange { min: -5, max: -5 })
  );
  assert_eq!(profile("sim_default_stalker_0").get_rank(), None);
  assert_eq!(profile("sim_default_stalker_0").get_reputation(), None);
  assert_eq!(profile("pinned").get_specific_character(), Some("zat_story"));

  Ok(())
}

#[test]
fn resolves_a_class_profile_to_its_random_characters_and_a_pinned_one_to_its_character() -> XrfResult {
  let characters: Characters = read_shipped("resolve")?;
  let resolve = |id: &str| -> Vec<&str> {
    characters
      .resolve_profile(characters.find_profile(id).expect("Expected the profile to be read"))
      .into_iter()
      .map(SpecificCharacter::get_id)
      .collect()
  };

  assert_eq!(resolve("sim_default_stalker_0"), ["sim_default_stalker_0_default_0"]);
  assert_eq!(resolve("pinned"), ["zat_story"]);
  assert!(resolve("ranked").is_empty());

  Ok(())
}

#[test]
fn reads_only_the_listed_files_and_reports_missing_unreadable_and_repeated_ones() -> XrfResult {
  let (characters, findings): (Characters, Vec<CharacterFinding>) = read_listed(
    "findings",
    &[
      ("character_desc_general.xml", CHARACTERS),
      (
        "character_desc_again.xml",
        r#"<xml><specific_character id="zat_story"><class>other</class></specific_character></xml>"#,
      ),
      (
        "character_desc_broken.xml",
        "<xml>\n#include \"gameplay\\missing.xml\"\n</xml>",
      ),
      ("npc_profile.xml", PROFILES),
      (
        "npc_profile_unlisted.xml",
        r#"<xml><character id="stray"><class>novice</class></character></xml>"#,
      ),
    ],
    &listed(
      &[
        "character_desc_general",
        "character_desc_again",
        "character_desc_broken",
      ],
      &["npc_profile_gone", "npc_profile"],
    ),
  )?;
  let kinds: Vec<CharacterFindingKind> = findings.iter().map(|finding| finding.kind).collect();

  assert_eq!(
    kinds,
    [
      CharacterFindingKind::Duplicate,
      CharacterFindingKind::Unreadable,
      CharacterFindingKind::Missing
    ]
  );
  assert_eq!(findings[0].logical_path, r"configs\gameplay\character_desc_again.xml");
  assert!(findings[0].message.starts_with("Character 'zat_story'"));
  assert!(findings[1].message.contains("missing.xml"));
  assert_eq!(findings[2].logical_path, r"configs\gameplay\npc_profile_gone.xml");

  assert_eq!(
    characters
      .find_character("zat_story")
      .and_then(SpecificCharacter::get_class),
    Some("zat_story")
  );
  assert!(characters.find_profile("stray").is_none());
  assert_eq!(characters.get_profiles().len(), 3);

  Ok(())
}

#[test]
fn reads_the_lists_system_ltx_holds_under_profiles() -> XrfResult {
  let system: Ltx = Ltx::read_from_str(
    "[profiles]\nfiles = npc_profile, npc_profile_mlr,\nspecific_characters_files = character_desc_general\n",
  )?;

  assert_eq!(
    CharacterListedFiles::from_system_ltx(&system),
    Some(listed(&["character_desc_general"], &["npc_profile", "npc_profile_mlr"]))
  );
  assert_eq!(
    CharacterListedFiles::from_system_ltx(&Ltx::read_from_str("[dialogs]\nfiles = dialogs\n")?),
    None
  );

  Ok(())
}
