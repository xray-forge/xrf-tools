use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconRenderConfig, ItemTree};
use xrf_item::{Item, ItemIconRender};
use xrf_output::OutputOptions;
use xrf_vfs::XrayLogicalPath;

use crate::arguments::{IconPictureArguments, IconViewArguments};

/// Flags for drawing a tree's items from their models: `--use-config` with the view and picture flags.
pub(crate) struct ItemRenderArguments;

impl ItemRenderArguments {
  const USE_CONFIG: &'static str = "use-config";

  /// Declares the flags, with `density` as the shown default, or without one when it depends on the tree.
  pub(crate) fn declare(command: Command, density: Option<u32>) -> Command {
    IconViewArguments::declare(
      IconPictureArguments::declare(
        command.arg(
          Arg::new(Self::USE_CONFIG)
            .help(
              "Draw each item as the section its configs name (inv_icon_render) says and leave out those saying none, \
               as the native game does; the flags given still come first",
            )
            .long(Self::USE_CONFIG)
            .action(ArgAction::SetTrue),
        ),
        density,
      ),
      None,
    )
  }

  /// Returns whether `item` names a model to draw; its render section counts only with `--use-config`.
  pub(crate) fn has_model(matches: &ArgMatches, item: &Item) -> bool {
    item.visual.is_some()
      || matches.get_flag(Self::USE_CONFIG) && matches!(item.icon_render, ItemIconRender::Section { .. })
  }

  /// Reads the settings of `item`: the given flags, then its configs with `--use-config`, then its category.
  ///
  /// `None` means that its configs keep it from being drawn.
  ///
  /// # Errors
  ///
  /// Returns an error when a flag names an unknown setting, or the item's render section is missing or invalid.
  pub(crate) fn read(matches: &ArgMatches, tree: &ItemTree, item: &Item) -> XrfResult<Option<IconRenderConfig>> {
    let find_shape = |path: &XrayLogicalPath| tree.find_shape(path);
    let config: Option<IconRenderConfig> = if matches.get_flag(Self::USE_CONFIG) {
      IconRenderConfig::read_item(&tree.configs.ltx, item, &find_shape)?
    } else {
      Some(IconRenderConfig::of_item(item, &find_shape))
    };
    let Some(mut config) = config else {
      return Ok(None);
    };

    IconViewArguments::apply(matches, &mut config.view);
    IconPictureArguments::apply(matches, &mut config)?;

    Ok(Some(config))
  }

  /// Warns how many of `items` have render configs that are ignored without `--use-config`.
  pub(crate) fn warn_of_unused<'a>(
    matches: &ArgMatches,
    items: impl IntoIterator<Item = &'a Item>,
    output: &OutputOptions,
  ) {
    if matches.get_flag(Self::USE_CONFIG) {
      return;
    }

    let described: usize = items
      .into_iter()
      .filter(|item| item.icon_render != ItemIconRender::Category)
      .count();

    if described > 0 {
      xrf_output::warning!(
        output,
        "{described} of the items say how the game draws them, or that it does not, left aside without --use-config"
      );
    }
  }
}
