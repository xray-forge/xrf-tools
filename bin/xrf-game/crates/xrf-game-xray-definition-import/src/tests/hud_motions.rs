use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_config::ConfigFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_model_xray_import::fixtures::{BankFixture, PartFixture};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74
hud = wpn_ak74_hud

[wpn_ak74_hud]
item_visual = weapons\\ak74_hud.ogf
anm_show = ak74_draw
anm_idle = ak74_idle
anm_idle_aim = ak74_aim, ak74_lost
anm_shots = ak74_shoot
anm_reload = ak74_reload
";

/// Imports a tree whose `ak74_hud.ogf` plays the animation files `banks`, of which it holds those with motions.
fn import(name: &str, banks: &[(&str, Option<&[&str]>)]) -> XrfResult<XrayDefinitionImport> {
  let references: Vec<&str> = banks.iter().map(|(bank, _)| *bank).collect();
  let mut files: Vec<(String, Vec<u8>)> = vec![
    (String::from("configs/system.ltx"), SYSTEM.as_bytes().to_vec()),
    (
      String::from("meshes/weapons/ak74_hud.ogf"),
      PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &references)?,
    ),
  ];

  for (bank, motions) in banks {
    if let Some(motions) = motions {
      files.push((format!("meshes/{bank}.omf"), BankFixture::new(motions).render()?));
    }
  }

  let files: Vec<(&str, Vec<u8>)> = files
    .iter()
    .map(|(path, bytes)| (path.as_str(), bytes.clone()))
    .collect();
  let root: PathBuf = GeneratedTree::fill(&format!("game/import-hud-motions-{name}"), &files)?;
  let project: LtxProject = LtxProject::open_at_roots_opt(
    &XrayRoots::one(root, XrayMountMode::Auto),
    Some("configs"),
    LtxProjectOptions::default(),
  )?;
  let system: ConfigFile = ConfigFile::of_resolution("system.ltx", project.system_ltx()?);

  XrayDefinitionImport::read_tree(&project, &system, None)
}

/// Returns the lines of the rifle's motions.
fn list_motions(import: &XrayDefinitionImport) -> Vec<String> {
  import
    .files
    .iter()
    .find(|file| file.path == "weapons/huds.ltx")
    .expect("the huds")
    .text
    .lines()
    .skip_while(|line| *line != "[weapon_hud.wpn_ak74_hud.motions]")
    .skip(1)
    .take_while(|line| !line.is_empty())
    .map(String::from)
    .collect()
}

/// Lines of the rifle's motions without any that says where it idles.
const PLAIN: [&str; 6] = [
  "draw.motion = ak74_draw",
  "idle.motion = ak74_idle",
  "aim.motion = ak74_aim",
  "aim.item_motion = ak74_lost",
  "shot.motion = ak74_shoot",
  "reload.motion = ak74_reload",
];

#[test]
fn says_where_a_weapon_idles_since_it_lacks_the_motion_of_the_hands() -> XrfResult {
  let import: XrayDefinitionImport = import(
    "idle",
    &[
      ("ak74_hud", Some(&["Idle", "ak74_reload"])),
      ("ak74_shots", Some(&["ak74_shoot2"])),
    ],
  )?;

  // A motion that the config names is kept, and one with a variant of its own needs no other.
  assert_eq!(
    list_motions(&import),
    [
      "draw.motion = ak74_draw",
      "draw.item_motion = idle",
      "idle.motion = ak74_idle",
      "idle.item_motion = idle",
      "aim.motion = ak74_aim",
      "aim.item_motion = ak74_lost",
      "shot.motion = ak74_shoot",
      "reload.motion = ak74_reload",
    ]
  );

  Ok(())
}

#[test]
fn says_nothing_of_a_model_without_an_idle_motion() -> XrfResult {
  let import: XrayDefinitionImport = import("no-idle", &[("ak74_hud", Some(&["ak74_reload"]))])?;

  assert_eq!(list_motions(&import), PLAIN);

  Ok(())
}

#[test]
fn notes_a_model_whose_animation_file_is_missing_and_does_not_say_that_it_idles() -> XrfResult {
  let import: XrayDefinitionImport = import("missing", &[("ak74_hud", Some(&["idle"])), ("ak74_lost", None)])?;
  let notes: Vec<String> = import
    .notes
    .iter()
    .map(ToString::to_string)
    .filter(|note| note.contains("item_visual"))
    .collect();

  assert_eq!(list_motions(&import), PLAIN);
  assert_eq!(notes.len(), 1, "{notes:?}");
  assert!(notes[0].contains("Animations 'ak74_lost' are not found"), "{notes:?}");

  Ok(())
}
