use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_error::{XrfError, XrfResult};
use xrf_item::{ITEM_CATEGORIES, Item, ItemCategory};

/// `--section` and `--category`: which of a tree's items a run draws.
#[derive(Debug, Default)]
pub(crate) struct ItemSelection {
  pub sections: Vec<String>,
  pub categories: Vec<ItemCategory>,
}

impl ItemSelection {
  const SECTION: &'static str = "section";
  const CATEGORY: &'static str = "category";

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::SECTION)
          .help("Section of an item to draw; repeat for each. Every item with a model by default")
          .long(Self::SECTION)
          .action(ArgAction::Append),
      )
      .arg(
        Arg::new(Self::CATEGORY)
          .help("Sort of item to draw; repeat for each. With --section too, an item of either is drawn")
          .long(Self::CATEGORY)
          .action(ArgAction::Append)
          .value_parser(PossibleValuesParser::new(
            ITEM_CATEGORIES.iter().map(|entry| Self::name(entry.label)),
          )),
      )
  }

  pub(crate) fn of(matches: &ArgMatches) -> Self {
    Self {
      sections: matches
        .get_many::<String>(Self::SECTION)
        .unwrap_or_default()
        .cloned()
        .collect(),
      categories: matches
        .get_many::<String>(Self::CATEGORY)
        .unwrap_or_default()
        .filter_map(|name| ITEM_CATEGORIES.iter().find(|entry| Self::name(entry.label) == *name))
        .map(|entry| entry.category)
        .collect(),
    }
  }

  /// The items of `items` the run draws: those asked for, or every one `has_model` finds a model for.
  ///
  /// # Errors
  ///
  /// Returns an error where a section asked for is no item's.
  pub(crate) fn select<'a>(&self, items: &'a [Item], has_model: impl Fn(&Item) -> bool) -> XrfResult<Vec<&'a Item>> {
    if let Some(unknown) = self
      .sections
      .iter()
      .find(|section| !items.iter().any(|item| item.section == **section))
    {
      return Err(XrfError::not_found(format!(
        "The configs declare no item '{unknown}' with an icon"
      )));
    }

    let is_everything: bool = self.sections.is_empty() && self.categories.is_empty();

    Ok(
      items
        .iter()
        .filter(|item| {
          // One asked for by name is told of where it has no model; the rest are silently no icons of this kind.
          self.sections.contains(&item.section)
            || has_model(item) && (is_everything || self.categories.contains(&item.category))
        })
        .collect(),
    )
  }

  /// A category's label as the command line spells it: `Outfits (light)` is `outfits-light`.
  fn name(label: &str) -> String {
    label
      .to_lowercase()
      .split(|it: char| !it.is_alphanumeric())
      .filter(|word| !word.is_empty())
      .collect::<Vec<&str>>()
      .join("-")
  }
}
