use xrf_ltx::{Condlist, Ltx};

/// Dialog that a logic section names for its NPC.
///
/// `xr_meet` passes the `meet_dialog` its condlist picks to `set_start_dialog`, and `xr_wounded` passes
/// `help_start_dialog`; the engine asserts on an undeclared id in both. `help_dialog` only marks the dialog that heals
/// the NPC, so a wrong one leaves the NPC unhealable.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct DialogLogicReference {
  pub(crate) section: String,
  pub(crate) field: &'static str,
  pub(crate) dialog: String,
  /// Whether the engine opens the dialog as the NPC's start dialog, and so asserts when nothing declares it.
  pub(crate) is_start_dialog: bool,
}

impl DialogLogicReference {
  const MEET_SCHEME: &'static str = "meet";
  const WOUNDED_SCHEME: &'static str = "wounded";
  const MEET_DIALOG_FIELD: &'static str = "meet_dialog";
  const HELP_START_DIALOG_FIELD: &'static str = "help_start_dialog";
  const HELP_DIALOG_FIELD: &'static str = "help_dialog";
  /// Value the schemes read as no dialog, which restores the character's own start dialog.
  const NONE: &'static str = "nil";

  /// Lists the dialogs that the `meet` and `wounded` sections of a config or an object's custom data name, in section
  /// order.
  ///
  /// A condlist that does not parse is skipped; the LTX check reports it.
  pub(crate) fn list_in(ltx: &Ltx) -> Vec<Self> {
    let mut references: Vec<Self> = Vec::new();

    for (name, section) in ltx {
      match Self::read_scheme(name) {
        Self::MEET_SCHEME => {
          let Some(Ok(condlist)) = section.get(Self::MEET_DIALOG_FIELD).map(Condlist::parse) else {
            continue;
          };

          for branch in condlist.branches {
            if let Some(dialog) = branch.result {
              references.extend(Self::read_value(name, Self::MEET_DIALOG_FIELD, &dialog));
            }
          }
        }
        Self::WOUNDED_SCHEME => {
          for field in [Self::HELP_START_DIALOG_FIELD, Self::HELP_DIALOG_FIELD] {
            if let Some(dialog) = section.get(field) {
              references.extend(Self::read_value(name, field, dialog));
            }
          }
        }
        _ => {}
      }
    }

    references
  }

  /// Reads the reference in a field's value; `None` when it names no dialog.
  fn read_value(section: &str, field: &'static str, value: &str) -> Option<Self> {
    let dialog: &str = value.trim();

    (!dialog.is_empty() && dialog != Self::NONE).then(|| Self {
      section: section.to_owned(),
      field,
      dialog: dialog.to_owned(),
      is_start_dialog: field != Self::HELP_DIALOG_FIELD,
    })
  }

  /// Returns the scheme of a logic section: its name up to the first `@`.
  fn read_scheme(section: &str) -> &str {
    section.split_once('@').map_or(section, |(scheme, _)| scheme)
  }
}
