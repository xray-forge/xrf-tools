use xrf_collections::{HashMap, HashSet};

use crate::project::gamedata_project::GamedataProject;
use crate::project::info_portions::info_portion_place::InfoPortionPlace;
use crate::project::info_portions::info_portion_role::InfoPortionRole;
use crate::project::info_portions::info_portion_script_functions::InfoPortionScriptFunctions;
use crate::project::info_portions::info_portion_table::InfoPortionTable;
use crate::project::scripts::gamedata_parsed_script::GamedataParsedScript;

/// Names spelled out in a tree's scripts, by use.
///
/// A call that `InfoPortionScriptFunctions` knows gives, takes or reads its names. The use of a name is unknown in any
/// other call, as a table key or value, and when it is built onto a literal prefix.
#[derive(Default)]
pub(crate) struct InfoPortionScriptNames<'a> {
  /// Names passed to a giving call, each with the first script and call giving it.
  pub(crate) given: HashMap<&'a str, InfoPortionPlace>,
  /// Names passed to a reading call.
  pub(crate) read: HashSet<&'a str>,
  /// Names passed to an unknown function or kept in a table.
  pub(crate) unknown: HashSet<&'a str>,
  /// Prefixes that scripts build a family of names onto.
  pub(crate) prefixes: HashSet<&'a str>,
  /// Every name passed to a call or kept in a table.
  pub(crate) named: HashSet<&'a str>,
  /// Scripts that did not read or parse, so their names are unknown.
  pub(crate) unread_count: usize,
}

impl<'a> InfoPortionScriptNames<'a> {
  /// Number of `_`-separated parts a concatenated prefix needs to count as a family of info portions.
  const NAME_PREFIX_PARTS: usize = 2;
  /// Character that ends a family's prefix, before the part a script appends.
  const NAME_SEPARATOR: char = '_';

  /// Collects the names of the parsed scripts, counting scripts that did not read or parse.
  pub(crate) fn read(project: &GamedataProject, scripts: &'a [GamedataParsedScript]) -> Self {
    let mut names: Self = Self::default();

    for script in scripts {
      let Some(lua) = script.get_script() else {
        names.unread_count += 1;
        continue;
      };

      for call in lua.get_string_calls() {
        let role: Option<InfoPortionRole> = call.get_function().and_then(InfoPortionScriptFunctions::find_role);

        for name in call.get_arguments() {
          names.named.insert(name);

          match role {
            Some(InfoPortionRole::Given) => {
              names.given.entry(name).or_insert_with(|| InfoPortionPlace {
                path: InfoPortionTable::resolve_report_path(project, &script.path),
                context: format!("script call '{}'", call.get_function().unwrap_or_default()),
              });
            }
            Some(InfoPortionRole::Read) => {
              names.read.insert(name);
            }
            // Taking a portion neither gives nor reads it.
            Some(_) => {}
            None => {
              names.unknown.insert(name);
            }
          }
        }
      }

      for value in lua.get_table_strings() {
        names.named.insert(value);
        names.unknown.insert(value);
      }

      names.prefixes.extend(
        lua
          .get_concatenation_prefixes()
          .iter()
          .map(String::as_str)
          .filter(|prefix| Self::is_name_prefix(prefix)),
      );
    }

    names
  }

  /// Returns whether scripts name a portion with an unknown use: in an unknown call, in a table, or through a family
  /// prefix.
  pub(crate) fn is_unknown(&self, name: &str) -> bool {
    self.unknown.contains(name)
      || self
        .prefixes
        .iter()
        .any(|prefix| name.len() > prefix.len() && name.starts_with(prefix))
  }

  /// Lists the script names shaped like info portion names, as candidates for a misspelling.
  pub(crate) fn list_identifiers(&self) -> impl Iterator<Item = &'a str> + '_ {
    self
      .named
      .iter()
      .copied()
      .filter(|name| Self::is_identifier(name) && name.contains(Self::NAME_SEPARATOR))
  }

  /// Returns whether a concatenated prefix opens a family of names: an identifier of at least two parts ending at a
  /// separator, such as `zat_b51_ordered_item_` or `jup_b221_`. A shorter one, such as `_`, `layer_`, `jup_` or
  /// `zat_b`, would match too many names.
  fn is_name_prefix(prefix: &str) -> bool {
    Self::is_identifier(prefix)
      && prefix.ends_with(Self::NAME_SEPARATOR)
      && prefix
        .split(Self::NAME_SEPARATOR)
        .filter(|part| !part.is_empty())
        .count()
        >= Self::NAME_PREFIX_PARTS
  }

  /// Returns whether a string is shaped like an info portion name: ASCII letters, digits and underscores.
  fn is_identifier(name: &str) -> bool {
    !name.is_empty()
      && name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == Self::NAME_SEPARATOR)
  }
}
