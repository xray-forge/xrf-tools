use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconRenderConfig, ModelRest};
use xrf_item::{Item, ItemIconRender};
use xrf_output::OutputOptions;
use xrf_vfs::XrayLogicalPath;

use crate::arguments::{IconPictureArguments, IconViewArguments};
use crate::item_tree::ItemTree;

/// `--use-config` with the flags of a view and a picture: how the items of a tree are drawn from their models.
pub(crate) struct ItemRenderArguments;

impl ItemRenderArguments {
  const USE_CONFIG: &'static str = "use-config";

  /// Declares the flags, the density shown at `density` or at none where it depends on the tree.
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

  /// Whether `item` names a model to draw, as far as the configs are asked.
  pub(crate) fn has_model(matches: &ArgMatches, item: &Item) -> bool {
    item.visual.is_some()
      || matches.get_flag(Self::USE_CONFIG) && matches!(item.icon_render, ItemIconRender::Section { .. })
  }

  /// How `item` of `tree` is drawn: as the flags given say, then as its configs do where they are asked, then as its
  /// category is; `None` where those configs keep it from being drawn.
  ///
  /// # Errors
  ///
  /// Returns an error for a flag no icon is drawn by, or a section of the configs that is missing or wrong.
  pub(crate) fn read(matches: &ArgMatches, tree: &ItemTree, item: &Item) -> XrfResult<Option<IconRenderConfig>> {
    let find_rest = |path: &XrayLogicalPath| ModelRest::find(path, tree.files.get_search());
    let config: Option<IconRenderConfig> = if matches.get_flag(Self::USE_CONFIG) {
      IconRenderConfig::read_item(&tree.configs.ltx, item, &find_rest)?
    } else {
      Some(IconRenderConfig::of_item(item, &find_rest))
    };
    let Some(mut config) = config else {
      return Ok(None);
    };

    IconViewArguments::apply(matches, &mut config.view);
    IconPictureArguments::apply(matches, &mut config)?;

    Ok(Some(config))
  }

  /// Warns of what the configs of `items` say of drawing them where they were not asked.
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
