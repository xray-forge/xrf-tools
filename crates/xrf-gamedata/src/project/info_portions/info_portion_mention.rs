use xrf_ltx::{Condlist, CondlistCondition, Ltx};

use crate::project::info_portions::info_portion_role::InfoPortionRole;

/// Mention of an info portion inside a file: the portion, its role, and what in the file names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct InfoPortionMention {
  pub(crate) name: String,
  pub(crate) role: InfoPortionRole,
  pub(crate) context: String,
}

impl InfoPortionMention {
  /// Separator between a logic field's arguments and condlists, as `xr_logic` reads `on_signal = signal | condlist`,
  /// `on_timer = time | condlist` and `hit_on_bone = bone | condlist | bone | condlist`.
  const SEGMENT_SEPARATOR: char = '|';
  /// Logic key naming an NPC's known info section, and the name of the default section.
  const KNOWN_INFO_KEY: &'static str = "known_info";

  /// Lists the info portions that a config's condlists read, give, take or pass to a function, and those its known info
  /// sections give. Each is named by section and key, and by `owner` for an object's custom data.
  ///
  /// A value is split at every `|`, and each segment with `{` or `%`, which enclose info portions, is read as a
  /// condlist. A segment that does not parse is skipped.
  pub(crate) fn list_in_ltx(ltx: &Ltx, owner: Option<&str>) -> Vec<Self> {
    let mut mentions: Vec<Self> = Vec::new();
    let place = |section_name: &str, key: &str| -> String {
      match owner {
        Some(owner) => format!("{owner} [{section_name}] {key}"),
        None => format!("[{section_name}] {key}"),
      }
    };

    for (section_name, section) in ltx {
      for (key, value) in section {
        if !value.contains(['{', '%']) {
          continue;
        }

        let context: String = place(section_name, key);

        for segment in value
          .split(Self::SEGMENT_SEPARATOR)
          .filter(|segment| segment.contains(['{', '%']))
        {
          if let Ok(condlist) = Condlist::parse(segment) {
            Self::add_condlist(&condlist, &context, &mut mentions);
          }
        }
      }
    }

    for known_info in Self::list_known_info_sections(ltx) {
      if let Some(section) = ltx.section(known_info) {
        for (key, _) in section {
          mentions.push(Self::new(
            key.trim(),
            InfoPortionRole::Given,
            &place(known_info, Self::KNOWN_INFO_KEY),
          ));
        }
      }
    }

    mentions
  }

  /// Lists the known info sections: those a `known_info` key names, and `[known_info]`, the default of `StalkerBinder`.
  /// Their portions count as given, since the actor gets them on searching the NPC's body
  /// (`CUIActorMenu::InitDeadBodySearchMode`).
  fn list_known_info_sections(ltx: &Ltx) -> Vec<&str> {
    let mut sections: Vec<&str> = vec![Self::KNOWN_INFO_KEY];

    for (_, section) in ltx {
      if let Some(named) = section.get(Self::KNOWN_INFO_KEY).map(str::trim)
        && !named.is_empty()
        && !sections.contains(&named)
      {
        sections.push(named);
      }
    }

    sections
  }

  pub(crate) fn new(name: &str, role: InfoPortionRole, context: &str) -> Self {
    Self {
      name: name.to_owned(),
      role,
      context: context.to_owned(),
    }
  }

  /// Adds the mentions of one condlist: conditions read, effects give or take, and function parameters are passed.
  fn add_condlist(condlist: &Condlist, context: &str, mentions: &mut Vec<Self>) {
    for branch in &condlist.branches {
      for condition in &branch.conditions {
        Self::add_condition(condition, InfoPortionRole::Read, context, mentions);
      }

      for effect in &branch.effects {
        let role: InfoPortionRole = match effect {
          CondlistCondition::InfoPortion { required: false, .. } => InfoPortionRole::Taken,
          _ => InfoPortionRole::Given,
        };

        Self::add_condition(effect, role, context, mentions);
      }
    }
  }

  /// Adds the mention of one condition or effect: an info portion with `role`, or each parameter of a function as
  /// passed.
  fn add_condition(condition: &CondlistCondition, role: InfoPortionRole, context: &str, mentions: &mut Vec<Self>) {
    match condition {
      CondlistCondition::InfoPortion { name, .. } => mentions.push(Self::new(name, role, context)),
      CondlistCondition::Function {
        parameters: Some(parameters),
        ..
      } => mentions.extend(
        parameters
          .iter()
          .map(|parameter| parameter.trim())
          .filter(|parameter| !parameter.is_empty())
          .map(|parameter| Self::new(parameter, InfoPortionRole::Passed, context)),
      ),
      _ => {}
    }
  }
}
