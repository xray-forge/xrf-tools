use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use xrf_report::Finding;
use xrf_testing::GeneratedResources;

use super::info_portions_verifier::InfoPortionsVerifier;
use super::verify_info_portions_result::GamedataInfoPortionsVerificationResult;
use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_read_options::GamedataProjectReadOptions;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct InfoPortionTree {
  root: PathBuf,
}

impl InfoPortionTree {
  fn new() -> Self {
    let unique: u64 = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
    let root: PathBuf = GeneratedResources::create_dir(&format!("gamedata_info_portions/fixture-{unique}")).unwrap();

    Self { root }.with("configs/system.ltx", "[actor]\nclass = O_ACTOR\n")
  }

  fn with(self, relative: &str, contents: &str) -> Self {
    let path: PathBuf = self.root.join(relative);

    xrf_fs::create_dir_all(path.parent().unwrap()).unwrap();
    xrf_fs::write(path, contents).unwrap();

    self
  }

  fn verify(&self) -> GamedataInfoPortionsVerificationResult {
    let project: GamedataProject = GamedataProject::open(&GamedataProjectReadOptions {
      root: self.root.clone(),
      ..Default::default()
    })
    .unwrap();

    InfoPortionsVerifier::new(&project, &GamedataProjectVerifyOptions::default())
      .verify()
      .unwrap()
  }
}

impl Drop for InfoPortionTree {
  fn drop(&mut self) {
    let _ = xrf_fs::remove_dir_all(&self.root);
  }
}

/// One portion is read behind a zone, one is misspelled, and one is given only by an unlisted dialog file.
const READER: &str = "[sr_idle@wait]\non_info = {+given_info +dialog_info +built_info_2 +data_info} sr_idle@next\n\
                      on_info2 = {-scripted_info -bone_info -passed_info} sr_idle@next\n\
                      on_actor_in_zone = zone | {+gone_info} sr_idle@next\n\
                      on_info3 = {+table_info -taken_info} sr_idle@next\n\
                      on_info4 = {+layer_info +given_inf0 +unlisted_info} sr_idle@next\n\
                      on_info5 = {+searched_info +default_searched_info +scene_info} sr_idle@next\n";

/// One NPC names its known info section and another uses the default one.
const KNOWN_INFO: &str = "[logic]\nknown_info = known_info@body\n\n[known_info@body]\nsearched_info\n";
const DEFAULT_KNOWN_INFO: &str = "[logic]\nactive = walker@idle\n\n[known_info]\ndefault_searched_info\n";

const SCENES: &str = "[zaton]\nscene_one = scene_info | walk_path | look_path | wpn_ak74\n";

/// Portions given by a plain effect, by the second condlist of a field, and by a condlist function.
const GIVER: &str = "[sr_idle@give]\non_info = sr_idle@nil %+given_info -taken_info%\n\
                     hit_on_bone = 4 | ph_door@open %+other_info% | 2 | ph_door@open %+bone_info%\n\
                     on_info2 = {=surge_started} | %=create_random_infop(passed_info:other_info)%\n";

const LISTED_SYSTEM: &str = "[dialogs]\nfiles = dialogs\n";

const GIVING_DIALOGS: &str = r#"<game_dialogs><dialog id="d"><phrase_list><phrase id="0"><give_info>dialog_info</give_info></phrase></phrase_list></dialog></game_dialogs>"#;

const UNLISTED_DIALOGS: &str = r#"<game_dialogs><dialog id="u"><phrase_list><phrase id="0"><give_info>unlisted_info</give_info></phrase></phrase_list></dialog></game_dialogs>"#;

/// Names mirrored as a constant, kept as data, passed to a call, and built onto a family prefix and onto a word.
const QUEST_SCRIPT: &str = "local names = { table_info = \"table_info\" }\nlocal orders = { ordered = \"data_info\" }\n\
                            function give(index)\n  db.actor:give_info_portion(\"scripted_info\")\n  \
                            db.actor:give_info_portion(\"built_info_\" .. index)\n  print(\"layer_\" .. index)\nend\n";

fn messages(result: &GamedataInfoPortionsVerificationResult) -> Vec<&str> {
  result.get_findings().iter().map(Finding::message).collect()
}

#[test]
fn reports_a_portion_read_that_nothing_gives() {
  let result: GamedataInfoPortionsVerificationResult = InfoPortionTree::new()
    .with("configs/system.ltx", LISTED_SYSTEM)
    .with("configs/scripts/reader.ltx", READER)
    .with("configs/scripts/giver.ltx", GIVER)
    .with("configs/gameplay/dialogs.xml", GIVING_DIALOGS)
    .with("configs/gameplay/dialogs_unlisted.xml", UNLISTED_DIALOGS)
    .with("configs/scripts/body.ltx", KNOWN_INFO)
    .with("configs/scripts/default_body.ltx", DEFAULT_KNOWN_INFO)
    .with("configs/scripts/scenes.ltx", SCENES)
    .with("scripts/quest.script", QUEST_SCRIPT)
    .verify();

  assert_eq!(
    messages(&result),
    [
      // One character from `given_info`, which a condlist gives.
      "Info portion 'given_inf0' is read by [sr_idle@wait] on_info4, but no condlist, dialog or spawned document \
       gives it and no script names it; did you mean 'given_info'?",
      "Info portion 'gone_info' is read by [sr_idle@wait] on_actor_in_zone, but no condlist, dialog or spawned \
       document gives it and no script names it",
      // `layer_` is a word rather than a family prefix, so building onto it gives nothing.
      "Info portion 'layer_info' is read by [sr_idle@wait] on_info4, but no condlist, dialog or spawned document \
       gives it and no script names it",
      "Info portion 'table_info' is read by [sr_idle@wait] on_info3, but no condlist, dialog or spawned document \
       gives it and no script names it",
      "Info portion 'taken_info' is read by [sr_idle@wait] on_info3, but no condlist, dialog or spawned document \
       gives it and no script names it",
      "Info portion 'unlisted_info' is read by [sr_idle@wait] on_info4, but no condlist, dialog or spawned document \
       gives it and no script names it; dialog 'u' phrase 0 of configs\\gameplay\\dialogs_unlisted.xml would, but \
       system.ltx does not list its file",
    ]
  );
  // Every finding is a warning, so a lenient run passes.
  assert_eq!(result.get_status(), GamedataVerificationStatus::Passed);
}

/// A script that reads a portion does not give it, so one only a reading call names is still never given.
#[test]
fn reports_a_portion_given_that_nothing_reads() {
  let result: GamedataInfoPortionsVerificationResult = InfoPortionTree::new()
    .with(
      "configs/scripts/giver.ltx",
      "[sr_idle@give]\non_info = sr_idle@nil %+dead_state +script_read_state +opening_state +disabling_state \
       +handed_state +keyed_state%\non_info2 = {+script_only_read} sr_idle@nil\n",
    )
    .with(
      "configs/gameplay/info_portions.xml",
      r#"<game_information_portions>
  <info_portion id="opening_state"><dialog>d</dialog></info_portion>
  <info_portion id="disabling_state"><disable>dead_state_old</disable></info_portion>
</game_information_portions>"#,
    )
    .with(
      "scripts/quest.script",
      "function check()\n  return has_alife_info(\"script_read_state\") and has_alife_info(\"script_only_read\")\nend\n\
       function hand()\n  handlers.store(\"handed_state\")\nend\nlocal supplies = { keyed_state = { ammo = 2 } }\n",
    )
    .verify();

  assert_eq!(
    messages(&result),
    [
      "Info portion 'script_only_read' is read by [sr_idle@give] on_info2, but no condlist, dialog or spawned document \
       gives it and no script names it",
      "Info portion 'dead_state' is given by [sr_idle@give] on_info, but no condlist, dialog or script reads it and \
       holding it does nothing",
    ]
  );
  assert_eq!(
    result
      .get_findings()
      .iter()
      .map(|finding| finding.rule_id().as_str())
      .collect::<Vec<&str>>(),
    ["info-portion.read-only", "info-portion.unread"]
  );
}

#[test]
fn reports_a_declaration_that_acts_for_a_portion_nothing_gives() {
  let result: GamedataInfoPortionsVerificationResult = InfoPortionTree::new()
    .with(
      "configs/gameplay/info_portions.xml",
      r#"<game_information_portions>
  <info_portion id="stranded_dialog"><dialog>d</dialog></info_portion>
  <info_portion id="stranded_disable"><disable>other</disable></info_portion>
  <info_portion id="given_dialog"><dialog>d</dialog></info_portion>
  <info_portion id="scene_dialog"><dialog>d</dialog></info_portion>
  <info_portion id="scripted_dialog"><dialog>d</dialog></info_portion>
  <info_portion id="plain_unused"></info_portion>
  <info_portion id="ui_pda"><disable>ui_pda_hide</disable></info_portion>
</game_information_portions>"#,
    )
    .with(
      "configs/scripts/giver.ltx",
      "[sr_idle@give]\non_info = sr_idle@nil %+given_dialog%\n",
    )
    .with(
      "configs/scripts/scenes.ltx",
      "[zaton]\nscene = scene_dialog | walk | look\n",
    )
    .with(
      "scripts/quest.script",
      "function give()\n  handlers.store(\"scripted_dialog\")\nend\n",
    )
    .verify();

  assert_eq!(
    messages(&result),
    [
      "Info portion 'stranded_dialog' is declared to open dialogs or take other portions away, but nothing gives it, \
       so that never happens",
      "Info portion 'stranded_disable' is declared to open dialogs or take other portions away, but nothing gives it, \
       so that never happens",
    ]
  );
  assert!(
    result
      .get_findings()
      .iter()
      .all(|finding| finding.rule_id().as_str() == "info-portion.unreachable")
  );
}

#[test]
fn skips_a_tree_naming_no_info_portion() {
  let result: GamedataInfoPortionsVerificationResult = InfoPortionTree::new().verify();

  assert_eq!(result.get_status(), GamedataVerificationStatus::Skipped);
}

#[test]
fn skips_a_tree_holding_no_scripts() {
  let result: GamedataInfoPortionsVerificationResult = InfoPortionTree::new()
    .with("configs/scripts/reader.ltx", READER)
    .verify();

  assert_eq!(messages(&result), Vec::<&str>::new());
  assert_eq!(result.get_status(), GamedataVerificationStatus::Skipped);
  assert_eq!(
    result.get_summary(),
    "16 info portions named, but no scripts, so which are never given is unknown"
  );
}
