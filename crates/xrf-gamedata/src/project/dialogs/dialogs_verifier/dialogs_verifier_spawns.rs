use std::path::{Path, PathBuf};

use xray_spawn::{AlifeObject, AlifeObjectTraderAbstract, SpawnFile};
use xrf_collections::{HashMap, HashSet};
use xrf_dialog::{Dialog, DialogPartners};
use xrf_ltx::Ltx;

use crate::project::dialogs::dialog_logic_reference::DialogLogicReference;
use crate::project::dialogs::dialogs_verifier::DialogsVerifier;
use crate::project::dialogs::verify_dialogs_result::GamedataDialogsVerificationResult;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;

/// NPCs placed by spawn files: their characters, and the start dialogs in their custom data.
impl DialogsVerifier<'_> {
  /// Verifies that every NPC of the spawn files resolves to a character, and that the dialogs in its custom data are
  /// declared. Returns the profiles of those NPCs.
  ///
  /// A new game reads every spawn object, and `CSE_ALifeTraderAbstract::STATE_Read` asserts on an undeclared character
  /// or profile and on a class without a `team_default` character.
  pub(super) fn verify_spawns(
    &self,
    partners: &DialogPartners,
    declared: &HashMap<&str, &Dialog>,
    result: &mut GamedataDialogsVerificationResult,
  ) -> HashSet<String> {
    let mut spawned: HashSet<String> = HashSet::new();

    for spawn_path in &self.project.spawn_paths() {
      if self.options.job.is_cancelled() {
        break;
      }

      // The spawns check reports a spawn file that does not read.
      let Ok(spawn_file) = self.project.read_parsed(spawn_path, SpawnFile::read_from_chunk) else {
        continue;
      };
      let path: PathBuf = self.report_path(spawn_path);

      for object in &spawn_file.alife_spawn.objects {
        spawned.extend(Self::verify_spawned_trader(partners, object, &path, result));
        self.verify_spawned_logic(declared, object, &path, result);
      }
    }

    spawned
  }

  /// Verifies that a spawned trader resolves, by its specific character or else by its profile, as
  /// `CSE_ALifeTraderAbstract::specific_character` does. Returns the profile, if one is read.
  fn verify_spawned_trader(
    partners: &DialogPartners,
    object: &AlifeObject,
    path: &Path,
    result: &mut GamedataDialogsVerificationResult,
  ) -> Option<String> {
    let trader: &AlifeObjectTraderAbstract = object.inherited.get_trader()?;
    let npc: String = format!("NPC '{}' of section [{}]", object.header.name, object.header.section);
    let character: &str = trader.specific_character.as_str();

    result.checked_references_count += 1;

    // With a named character, the engine never reads the profile.
    if !character.is_empty() {
      if !partners.get_characters().contains_key(character) {
        result.missing_references_count += 1;
        result.fail(
          GamedataVerificationRule::DialogSpawnUnresolved,
          path,
          format!("{npc} is spawned as character '{character}', which no character file declares"),
        );
      }

      return None;
    }

    let id: &str = trader.character_profile.as_str();
    let message: Option<String> = match partners.find_profile(id) {
      None => Some(format!(
        "{npc} is spawned with profile '{id}', which no profile file declares"
      )),
      Some(profile) if !partners.is_profile_resolvable(profile) => Some(format!(
        "{npc} is spawned with a profile no character resolves: {}",
        Self::describe_unresolved(profile)
      )),
      Some(_) => None,
    };

    if let Some(message) = message {
      result.missing_references_count += 1;
      result.fail(GamedataVerificationRule::DialogSpawnUnresolved, path, message);
    }

    Some(id.to_owned())
  }

  /// Verifies that the dialogs in the `meet` and `wounded` sections of an object's custom data are declared.
  ///
  /// Custom data that does not parse is skipped; the particles check reports it.
  fn verify_spawned_logic(
    &self,
    declared: &HashMap<&str, &Dialog>,
    object: &AlifeObject,
    path: &Path,
    result: &mut GamedataDialogsVerificationResult,
  ) {
    let Some(custom_data) = object.inherited.get_custom_data() else {
      return;
    };

    if custom_data.trim().is_empty() {
      return;
    }

    let Ok(ltx) = Ltx::read_from_str(custom_data) else {
      return;
    };
    let owner: String = format!("NPC '{}'", object.header.name);

    for reference in DialogLogicReference::list_in(&ltx) {
      self.verify_logic_reference(declared, &reference, path, Some(&owner), result);
    }
  }
}
