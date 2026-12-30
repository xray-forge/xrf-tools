use xrf_collections::HashSet;
use xrf_dialog::DialogPartners;
use xrf_ltx::Ltx;

use crate::project::dialogs::dialogs_verifier::DialogsVerifier;
use crate::project::dialogs::squads::dialog_squad_member::DialogSquadMember;
use crate::project::dialogs::squads::dialog_squad_spawns::DialogSquadSpawns;
use crate::project::dialogs::verify_dialogs_result::GamedataDialogsVerificationResult;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;

/// NPCs placed by the squads that configs spawn.
impl DialogsVerifier<'_> {
  /// Verifies that every squad the configs spawn and every NPC section a squad lists is declared, and that the profiles
  /// of spawned squads resolve to a character. Returns those profiles.
  ///
  /// `alife():create` asserts on an undeclared section, and `CSE_ALifeTraderAbstract::specific_character` on a profile
  /// that is undeclared or resolves to no character. An undeclared NPC section listed only by squads that nothing
  /// spawns is a warning, since only a script could create such a squad.
  pub(super) fn verify_squads(
    &self,
    partners: &DialogPartners,
    system: &Ltx,
    result: &mut GamedataDialogsVerificationResult,
  ) -> HashSet<String> {
    let squads: DialogSquadSpawns = DialogSquadSpawns::read(self.project, system, &self.options.job);
    let Ok(path) = self.project.ltx_project.system_ltx_report_path() else {
      return HashSet::new();
    };

    for (squad, named_in) in &squads.missing_squads {
      result.checked_references_count += 1;
      result.missing_references_count += 1;
      result.fail(
        GamedataVerificationRule::DialogSquadMissing,
        named_in,
        format!("Squad [{squad}] is spawned here, but no section declares it"),
      );
    }

    for member in &squads.missing_members {
      result.checked_references_count += 1;
      result.missing_references_count += 1;
      result.fail(
        GamedataVerificationRule::DialogSquadMissing,
        &path,
        Self::describe_missing_member(member),
      );
    }

    for member in &squads.unspawned_missing_members {
      result.checked_references_count += 1;
      result.missing_references_count += 1;
      result.tolerate(
        GamedataVerificationRule::DialogSquadMissing,
        &path,
        format!("{}; no config spawns the squad", Self::describe_missing_member(member)),
      );
    }

    for (id, member) in &squads.profiles {
      let npc: String = format!("Squad [{}] places NPC section [{}]", member.squad, member.section);
      let message: Option<String> = match partners.find_profile(id) {
        None => Some(format!("{npc} with profile '{id}', which no profile file declares")),
        Some(profile) if !partners.is_profile_resolvable(profile) => Some(format!(
          "{npc} with a profile no character resolves: {}",
          Self::describe_unresolved(profile)
        )),
        Some(_) => None,
      };

      result.checked_references_count += 1;

      if let Some(message) = message {
        result.missing_references_count += 1;
        result.fail(GamedataVerificationRule::DialogSpawnUnresolved, &path, message);
      }
    }

    squads.profiles.into_keys().collect()
  }

  /// Describes an undeclared NPC section listed by a squad.
  fn describe_missing_member(member: &DialogSquadMember) -> String {
    format!(
      "Squad [{}] lists NPC section [{}], which no section declares",
      member.squad, member.section
    )
  }
}
