use crate::rule::{AssetExclusion, AssetRule};
use crate::tests::fixtures::Trees;

#[test]
fn keeps_every_game_file_and_names_what_is_none() {
  for path in [
    "configs\\system.ltx",
    "levels\\l01\\level",
    "levels\\l01\\level.ai",
    "shaders\\r1\\.s",
    "notes.txt",
  ] {
    assert_eq!(AssetRule::claim(&Trees::path(path)), Ok(AssetRule::Kept), "{path}");
  }

  for (path, reason) in [
    ("objects\\crate.object", "SDK source"),
    ("levels\\l01.level", "SDK source"),
    ("levels\\l01\\spawn.part", "SDK source"),
    ("objects\\crate.object.xrf.json", "record of the tools"),
    ("configs\\nul.ltx", "nul.ltx"),
  ] {
    let refusal = AssetRule::claim(&Trees::path(path)).expect_err(path);

    assert_eq!(refusal.path, Trees::path(path));
    assert!(refusal.reason.contains(reason), "{refusal:?}");
  }
}

#[test]
fn excludes_a_folder_with_what_it_holds_or_every_name_a_wildcard_starts() {
  let folder: AssetExclusion = "Configs/MP".parse().expect("an exclusion");
  let levels: AssetExclusion = "levels\\mp_*".parse().expect("an exclusion");

  assert!(folder.matches(&Trees::path("configs\\mp\\rank.ltx")));
  assert!(!folder.matches(&Trees::path("configs\\mp_ranks.ltx")));
  assert!(levels.matches(&Trees::path("levels\\mp_pool\\level")));
  assert!(!levels.matches(&Trees::path("levels\\l01\\level")));
  assert_eq!([folder.to_string(), levels.to_string()], ["configs/mp", "levels/mp_*"]);

  for text in ["", "*", "levels\\*", "levels\\*_mp", "..\\levels"] {
    assert!(text.parse::<AssetExclusion>().is_err(), "'{text}'");
  }
}
