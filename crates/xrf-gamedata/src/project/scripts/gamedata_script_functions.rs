use xrf_collections::{HashMap, HashSet};
use xrf_job::JobHandle;

use crate::project::gamedata_project::GamedataProject;
use crate::project::scripts::gamedata_parsed_script::GamedataParsedScript;
use crate::project::scripts::scripts_verifier::ScriptsVerifier;

/// Functions that a tree's scripts define for the engine to call by name, as `CScriptEngine::function_object` finds
/// them.
///
/// The engine splits a name at its last dot into a namespace and a function. It loads the script directly under
/// `scripts` that the namespace's first part names, if there is one, and looks the function up in the namespace's
/// table. A name without a dot is looked up in `_G`, which `_g.script` fills.
///
/// xrf-engine fills those tables at run time through `extern`, so a name registered that way in any script counts as
/// defined.
#[derive(Default)]
pub(crate) struct GamedataScriptFunctions {
  /// Functions of each namespace's script, by lowercase namespace, since the file system ignores case.
  namespaces: HashMap<String, HashSet<String>>,
  /// Namespaces whose script did not read or parse, so their functions are unknown.
  unread: HashSet<String>,
  /// Dotted names registered through `extern`, as written.
  registered: HashSet<String>,
  /// Whether some script did not read or parse, so it may register unknown names through `extern`.
  is_registration_hidden: bool,
}

impl GamedataScriptFunctions {
  const SCRIPTS_DIRECTORY: &'static str = "scripts\\";
  const SCRIPT_EXTENSION: &'static str = ".script";
  /// Lowercase name of the script that fills `_G`, used as the namespace of a name without a dot.
  const GLOBAL_NAMESPACE: &'static str = "_g";

  /// Reads the functions of every runtime script, or `None` for a tree without scripts, such as a mod that relies on
  /// the game's.
  pub(crate) fn read(project: &GamedataProject, job: &JobHandle) -> Option<Self> {
    let scripts: Vec<GamedataParsedScript> = ScriptsVerifier::parse_runtime_scripts(project, job);

    if scripts.is_empty() {
      return None;
    }

    let mut functions: Self = Self::default();

    for parsed in &scripts {
      functions.add(parsed);
    }

    Some(functions)
  }

  /// Adds the names one script registers and, when it lies directly under `scripts`, the functions of its namespace.
  fn add(&mut self, parsed: &GamedataParsedScript) {
    let namespace: Option<String> = Self::find_namespace(&parsed.path);

    let Some(script) = parsed.get_script() else {
      // The scripts check reports the script; its functions and registered names are unknown.
      self.unread.extend(namespace);
      self.is_registration_hidden = true;

      return;
    };

    self.registered.extend(script.get_registered_names().iter().cloned());

    if let Some(namespace) = namespace {
      self
        .namespaces
        .entry(namespace)
        .or_default()
        .extend(script.get_global_functions().iter().cloned());
    }
  }

  /// Returns whether the scripts define nothing under a name. Returns `false` when an unread script may define it, as
  /// the name's namespace or through `extern`.
  pub(crate) fn is_missing(&self, name: &str) -> bool {
    if self.registered.contains(name) {
      return false;
    }

    let (namespace, function) = name.rsplit_once('.').unwrap_or((Self::GLOBAL_NAMESPACE, name));
    let file: String = namespace.split('.').next().unwrap_or(namespace).to_ascii_lowercase();

    if self.unread.contains(&file) {
      return false;
    }

    let is_defined: bool = self
      .namespaces
      .get(&namespace.to_ascii_lowercase())
      .is_some_and(|functions| functions.contains(function));

    !is_defined && !self.is_registration_hidden
  }

  /// Finds the namespace a script fills: its file name, for a script directly under `scripts`.
  fn find_namespace(logical_path: &str) -> Option<String> {
    let lowercase: String = logical_path.to_ascii_lowercase();
    let name: &str = lowercase
      .strip_prefix(Self::SCRIPTS_DIRECTORY)?
      .strip_suffix(Self::SCRIPT_EXTENSION)?;

    (!name.contains('\\')).then(|| name.to_owned())
  }
}
