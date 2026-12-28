use xrf_game_wire::GameLaunchOptionDescription;

use crate::docs::entry::game_docs_entry::GameDocsEntry;
use crate::docs::game_docs_text::GameDocsText;

/// Writer of the entries of the command line's options and arguments.
pub(crate) struct GameLaunchEntry;

impl GameLaunchEntry {
  /// Creates the entry of a positional `argument`.
  pub(crate) fn create_argument(argument: &GameLaunchOptionDescription) -> GameDocsEntry {
    Self::create(format!("<{}>", Self::get_value_name(argument)), argument)
  }

  pub(crate) fn create_option(option: &GameLaunchOptionDescription) -> GameDocsEntry {
    let name: String = if option.is_flag {
      format!("--{}", option.name)
    } else {
      format!("--{} <{}>", option.name, Self::get_value_name(option))
    };

    Self::create(name, option)
  }

  /// Returns the name that stands for the value of `option` in the usage.
  pub(crate) fn get_value_name(option: &GameLaunchOptionDescription) -> &str {
    option.value_name.as_deref().unwrap_or(&option.name)
  }

  fn create(name: String, option: &GameLaunchOptionDescription) -> GameDocsEntry {
    let values: &[String] = &option.possible_values;

    GameDocsEntry {
      name,
      id: option.name.clone(),
      is_required: option.is_required,
      default: option.default.as_ref().map(|value| format!("`{value}`")),
      takes: (!values.is_empty()).then(|| GameDocsText::format_words(values.iter().map(String::as_str))),
      about: GameDocsText::format_about(&option.help, option.availability),
      ..GameDocsEntry::default()
    }
  }
}
