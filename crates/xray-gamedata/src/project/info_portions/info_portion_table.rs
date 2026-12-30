use std::path::{Path, PathBuf};
use std::sync::Arc;

use xray_spawn::SpawnFile;
use xrf_collections::HashSet;
use xrf_collections::indexmap::{IndexMap, IndexSet};
use xrf_dialog::{
  DialogElementKind, DialogListedFiles, DialogPartners, DialogProject, DialogProjectLayout, DialogProjectMode,
  DialogReferenceDescriptor,
};
use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_ltx::{Ltx, LtxResolution};
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots, XraySearch};

use crate::project::gamedata_config_visit::GamedataConfigVisit;
use crate::project::gamedata_project::GamedataProject;
use crate::project::info_portions::info_portion_mention::InfoPortionMention;
use crate::project::info_portions::info_portion_place::InfoPortionPlace;
use crate::project::info_portions::info_portion_role::InfoPortionRole;
use crate::project::info_portions::info_portion_script_names::InfoPortionScriptNames;
use crate::project::info_portions::info_portion_uses::InfoPortionUses;
use crate::project::scripts::gamedata_parsed_script::GamedataParsedScript;
use crate::project::scripts::scripts_verifier::ScriptsVerifier;

/// Every info portion a tree names, with its uses in info portion files, condlists, dialogs, spawned documents and
/// scripts.
///
/// The engine keeps an info portion as a flag on the actor, declared or not (`CInfoPortion::load_shared` accepts an
/// undeclared id in Call of Pripyat), so only the spelling ties its uses together.
#[derive(Default)]
pub(crate) struct InfoPortionTable {
  uses: IndexMap<String, InfoPortionUses>,
  /// Names passed to condlist functions, matched with the other sources' portions once all are read.
  passed: HashSet<String>,
  /// Identifier-shaped names in script calls and tables, in the order found.
  script_names: IndexSet<String>,
  /// Runtime scripts in the tree, including unread ones.
  scripts_count: u32,
  /// Runtime scripts that did not read or parse, so their names are unknown.
  unread_scripts_count: u32,
  /// Configs that did not resolve, so their condlists are unknown.
  unread_configs_count: u32,
}

impl InfoPortionTable {
  /// Info portions that Call of Pripyat's engine gives the actor itself, for opening and closing the PDA
  /// (`UIPdaWnd.cpp`), showing and hiding the talk window (`UITalkDialogWnd.cpp`), and the PDA map's local view
  /// (`UIMapWnd.cpp`).
  ///
  /// Shadow of Chernobyl's `ui_inventory`, `ui_trade`, `ui_car_body` and `ui_talk`, which vanilla still declares, are
  /// not among them.
  const ENGINE_GIVEN: [&'static str; 5] = [
    "ui_pda",
    "ui_pda_hide",
    "ui_talk_show",
    "ui_talk_hide",
    "ui_pda_map_local",
  ];
  /// Debug scenes of vanilla's developer menu, each starting with an info portion it gives.
  const SCENES_PATH: &'static str = "configs\\scripts\\scenes.ltx";
  /// Separator of a debug scene's fields: info portion, walk path, look path and items.
  const SCENE_FIELD_SEPARATOR: char = '|';

  /// Reads every use in a tree: the info portion and dialog files `system.ltx` lists, the configs, the spawn files with
  /// their custom data, and the scripts.
  ///
  /// # Errors
  ///
  /// Returns an error when the dialogs prefix is not a valid logical path.
  pub(crate) fn read(project: &GamedataProject, job: &JobHandle) -> XrfResult<Self> {
    let mut table: Self = Self::default();
    let system: Option<Arc<LtxResolution>> = project.ltx_project.system_ltx().ok();
    let listed: Option<DialogListedFiles> = system
      .as_ref()
      .and_then(|system| DialogListedFiles::from_system_ltx(&system.ltx));

    table.add_dialogs(project, listed.as_ref())?;
    table.add_configs(project, job);
    table.add_debug_scenes(project);
    table.add_spawns(project, job);
    table.add_scripts(project, job);
    table.mark_passed();
    table.mark_given_by_engine();

    Ok(table)
  }

  /// Returns the uses of each info portion, in the order found.
  pub(crate) fn get_uses(&self) -> &IndexMap<String, InfoPortionUses> {
    &self.uses
  }

  /// Lists the names a misspelling may stand for, those given and those in scripts, in a fixed order.
  pub(crate) fn list_known_names(&self) -> Vec<&str> {
    let mut names: Vec<&str> = self
      .uses
      .iter()
      .filter(|(_, uses)| uses.given.is_some())
      .map(|(name, _)| name.as_str())
      .chain(self.script_names.iter().map(String::as_str))
      .collect();

    names.sort_unstable();
    names.dedup();
    names
  }

  pub(crate) fn get_scripts_count(&self) -> u32 {
    self.scripts_count
  }

  pub(crate) fn get_unread_scripts_count(&self) -> u32 {
    self.unread_scripts_count
  }

  pub(crate) fn get_unread_configs_count(&self) -> u32 {
    self.unread_configs_count
  }

  /// Adds the info portions that info portion files declare and dialogs give, take and read, and those that unlisted
  /// dialog files would give.
  ///
  /// Files come from the lists of `system.ltx`, or by name when it has none. A condition on an entry phrase that no
  /// phrase leads back to is left out, since the engine never reads it.
  fn add_dialogs(&mut self, project: &GamedataProject, listed: Option<&DialogListedFiles>) -> XrfResult {
    let search: XraySearch = project.search().clone();
    let roots: XrayRoots = XrayRoots::one(project.root().to_path_buf(), XrayMountMode::Auto);
    let layout: DialogProjectLayout = DialogProjectLayout {
      is_text_skipped: true,
      ..DialogProjectLayout::new(DialogProjectMode::Gamedata)
    };
    // Fails for a tree without dialog files, such as a config mod, which then has none to read.
    let named: Option<DialogProject> = DialogProject::from_search(search.clone(), &roots, &layout).ok();
    let listed_dialogs: Option<DialogProject> =
      listed.map(|listed| DialogProject::from_listed(search, &roots, &layout, listed));
    let dialogs: Option<&DialogProject> = listed_dialogs.as_ref().or(named.as_ref());
    // Partners from the listed files, or from files named as partner files.
    let partners: &DialogPartners = project.get_dialog_partners()?;

    for info_portion in partners.get_info_portions().values() {
      let id: &str = info_portion.get_id();
      let path: PathBuf = Self::resolve_report_path(project, info_portion.get_logical_path());

      self.record_use(
        id,
        InfoPortionRole::Declared,
        InfoPortionPlace {
          path: path.clone(),
          context: format!("info_portion '{id}'"),
        },
      );

      // Holding the portion opens its dialogs, and giving it takes its `<disable>` list away (`InfoPortion.cpp`).
      if !info_portion.get_dialogs().is_empty() || !info_portion.get_disables().is_empty() {
        self.uses.entry(id.to_owned()).or_default().is_effective = true;
      }

      for disabled in info_portion.get_disables() {
        self.record_use(
          disabled,
          InfoPortionRole::Taken,
          InfoPortionPlace {
            path: path.clone(),
            context: format!("info_portion '{id}' <disable>"),
          },
        );
      }
    }

    if let Some(dialogs) = dialogs {
      for reference in Self::list_info_references(dialogs) {
        let role: InfoPortionRole = match reference.element.kind {
          DialogElementKind::GiveInfo => InfoPortionRole::Given,
          DialogElementKind::DisableInfo => InfoPortionRole::Taken,
          _ => InfoPortionRole::Read,
        };

        self.add_dialog_reference(project, &reference, role);
      }
    }

    // An unlisted dialog file that would give a portion explains why it is never given.
    if let Some(listed) = listed
      && let Some(named) = &named
    {
      for reference in Self::list_info_references(named) {
        if reference.element.kind == DialogElementKind::GiveInfo
          && !listed.is_dialog_file(DialogProjectMode::DIALOGS_PREFIX, &reference.logical_path)
        {
          self.add_dialog_reference(project, &reference, InfoPortionRole::GivenUnlisted);
        }
      }
    }

    Ok(())
  }

  /// Lists every info portion element that the engine reads from a project's dialogs.
  fn list_info_references(dialogs: &DialogProject) -> Vec<DialogReferenceDescriptor> {
    dialogs
      .list_references(|element| element.get_kind().is_info_portion())
      .into_iter()
      .filter(|reference| !reference.is_ignored)
      .collect()
  }

  fn add_dialog_reference(
    &mut self,
    project: &GamedataProject,
    reference: &DialogReferenceDescriptor,
    role: InfoPortionRole,
  ) {
    let mut context: String = match &reference.phrase_id {
      Some(phrase) => format!("dialog '{}' phrase {phrase}", reference.dialog_id),
      None => format!("dialog '{}'", reference.dialog_id),
    };

    // The finding is about another file, so it names this dialog's file by its engine path.
    if role == InfoPortionRole::GivenUnlisted {
      context.push_str(&format!(" of {}", reference.logical_path));
    }

    self.record_use(
      &reference.element.value,
      role,
      InfoPortionPlace {
        path: Self::resolve_report_path(project, &reference.logical_path),
        context,
      },
    );
  }

  /// Adds the info portions of every config's condlists. A config that does not resolve is counted here and reported by
  /// the LTX check.
  fn add_configs(&mut self, project: &GamedataProject, job: &JobHandle) {
    for GamedataConfigVisit { path, outcome } in
      project.visit_configs(job, |ltx, _| InfoPortionMention::list_in_ltx(ltx, None))
    {
      let Ok(mentions) = outcome else {
        self.unread_configs_count += 1;
        continue;
      };

      for mention in mentions {
        self.add_mention(mention, &path);
      }
    }
  }

  /// Adds the info portions that start the debug scenes of `scripts\scenes.ltx`.
  ///
  /// Each level's section maps a scene to `info | walk | look | items`. Vanilla's developer menu (`ui_scenes.script`)
  /// gives the first field to jump into a quest, so a quest reading it is not a misspelling.
  fn add_debug_scenes(&mut self, project: &GamedataProject) {
    let Ok(path) = XrayLogicalPath::new(Self::SCENES_PATH) else {
      return;
    };
    // A tree may have no scenes; the LTX check reports a file that does not resolve.
    let Ok(scenes) = project.ltx_project.read_resolution(&path) else {
      return;
    };
    let reported: PathBuf = project.ltx_project.path_of(&path);

    for (level, section) in &scenes.ltx {
      for (scene, value) in section {
        let Some(info_portion) = value
          .split(Self::SCENE_FIELD_SEPARATOR)
          .next()
          .map(str::trim)
          .filter(|info_portion| !info_portion.is_empty())
        else {
          continue;
        };

        self.record_use(
          info_portion,
          InfoPortionRole::GivenByDebugScene,
          InfoPortionPlace {
            path: reported.clone(),
            context: format!("debug scene '{scene}' of [{level}] in scripts\\scenes.ltx"),
          },
        );
      }
    }
  }

  /// Adds the info portions that spawned documents give, and those in the condlists of spawned objects' custom data.
  /// The spawns check reports a spawn file that does not read.
  fn add_spawns(&mut self, project: &GamedataProject, job: &JobHandle) {
    for spawn_path in project.spawn_paths() {
      if job.is_cancelled() {
        return;
      }

      let Ok(spawn) = project.read_parsed(&spawn_path, SpawnFile::read_from_chunk) else {
        continue;
      };
      let path: PathBuf = Self::resolve_report_path(project, &spawn_path);

      for object in &spawn.alife_spawn.objects {
        let owner: String = format!("object '{}'", object.header.name);

        if let Some(info_portion) = object.inherited.get_info_portion() {
          self.add_mention(
            InfoPortionMention::new(info_portion, InfoPortionRole::Given, &owner),
            &path,
          );
        }

        // The particles check reports custom data that does not parse.
        let Some(Ok(ltx)) = object
          .inherited
          .get_custom_data()
          .filter(|custom_data| !custom_data.trim().is_empty())
          .map(|custom_data| Ltx::read_from_str(custom_data))
        else {
          continue;
        };

        for mention in InfoPortionMention::list_in_ltx(&ltx, Some(&owner)) {
          self.add_mention(mention, &path);
        }
      }
    }
  }

  /// Adds the uses that scripts make of names from the other sources. A script that does not read or parse is counted
  /// here and reported by the scripts check.
  fn add_scripts(&mut self, project: &GamedataProject, job: &JobHandle) {
    let parsed: Vec<GamedataParsedScript> = ScriptsVerifier::parse_runtime_scripts(project, job);
    let mut names: InfoPortionScriptNames<'_> = InfoPortionScriptNames::read(project, &parsed);

    self.scripts_count = u32::try_from(parsed.len()).unwrap_or(u32::MAX);
    self.unread_scripts_count = u32::try_from(names.unread_count).unwrap_or(u32::MAX);

    // A string no other source names is not treated as an info portion.
    for (name, uses) in &mut self.uses {
      if let Some(place) = names.given.remove(name.as_str()) {
        uses.given.get_or_insert(place);
      }

      uses.is_script_read = names.read.contains(name.as_str());
      uses.is_scripted = names.is_unknown(name);
    }

    self.script_names = names.list_identifiers().map(str::to_owned).collect();
  }

  /// Marks the portions passed to a condlist function, once every other source is read.
  fn mark_passed(&mut self) {
    for (name, uses) in &mut self.uses {
      uses.is_passed = self.passed.contains(name);
    }
  }

  /// Marks the portions that the engine's windows give the actor (`InventoryUtilities::SendInfoToActor`).
  fn mark_given_by_engine(&mut self) {
    for name in Self::ENGINE_GIVEN {
      if let Some(uses) = self.uses.get_mut(name) {
        uses.is_given_by_engine = true;
      }
    }
  }

  fn add_mention(&mut self, mention: InfoPortionMention, path: &Path) {
    self.record_use(
      &mention.name,
      mention.role,
      InfoPortionPlace {
        path: path.to_path_buf(),
        context: mention.context,
      },
    );
  }

  /// Records one use, keeping the first place of each role. A name passed to a condlist function is kept aside, since
  /// it may be a squad, a smart terrain or a number; it counts only when another use names the same portion.
  fn record_use(&mut self, name: &str, role: InfoPortionRole, place: InfoPortionPlace) {
    if role == InfoPortionRole::Passed {
      self.passed.insert(name.to_owned());

      return;
    }

    let uses: &mut InfoPortionUses = self.uses.entry(name.to_owned()).or_default();

    if let Some(first) = Self::find_first_place(uses, role) {
      first.get_or_insert(place);
    }
  }

  /// Returns the slot for the first place of a role, or `None` for a role whose place is not kept.
  fn find_first_place(uses: &mut InfoPortionUses, role: InfoPortionRole) -> Option<&mut Option<InfoPortionPlace>> {
    match role {
      InfoPortionRole::Declared => Some(&mut uses.declared),
      InfoPortionRole::Given => Some(&mut uses.given),
      InfoPortionRole::GivenUnlisted => Some(&mut uses.given_unlisted),
      InfoPortionRole::GivenByDebugScene => Some(&mut uses.given_by_debug_scene),
      InfoPortionRole::Taken => Some(&mut uses.taken),
      InfoPortionRole::Read => Some(&mut uses.read),
      InfoPortionRole::Passed => None,
    }
  }

  /// Returns the path a finding reports: the file on disk when there is one, else the logical path.
  pub(crate) fn resolve_report_path(project: &GamedataProject, logical_path: &str) -> PathBuf {
    XrayLogicalPath::new(logical_path)
      .map(|path| project.ltx_project.path_of(&path))
      .unwrap_or_else(|_| PathBuf::from(logical_path))
  }
}
