use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_item::{Item, ItemIconRender};
use xrf_ltx::{LtxFieldOrigin, Section};
use xrf_ltx_project::LtxTreeEditor;

use crate::items::{ItemRenderChange, ItemTree};
use crate::settings::IconRenderConfig;

/// Writes how items are drawn into the configs of their tree.
///
/// Each item names a section with its settings: the one it already names when no other item uses it, or else a new
/// `icon_<item>` beside the item. So changing one item never changes another, except those that inherit its naming and
/// have no render of their own.
///
/// Only fields that change are written, each on its existing line when it has one. A new section holds only what
/// differs from how the item is drawn without it.
pub struct ItemRenderEdit<'a> {
  tree: &'a ItemTree,
}

impl<'a> ItemRenderEdit<'a> {
  /// Creates an edit of the configs of `tree`.
  pub fn new(tree: &'a ItemTree) -> Self {
    Self { tree }
  }

  /// Writes all `changes` through `editor`, in order.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when it does not exist, is changed twice, or its configs changed since they were
  /// read, and when its `icon_<item>` section draws another item, inherits fields or holds keys that are not icon
  /// settings.
  pub fn apply(&self, editor: &mut LtxTreeEditor<'_>, changes: &[ItemRenderChange]) -> XrfResult {
    let mut changed: HashSet<&str> = HashSet::default();

    for ItemRenderChange {
      section: name,
      read,
      render,
    } in changes
    {
      if !changed.insert(name) {
        return Err(XrfError::invalid(format!("'{name}' is to be drawn two ways at once")));
      }

      if self.tree.read_icon(name)?.configured != *read {
        return Err(XrfError::invalid(format!(
          "How '{name}' is drawn was changed in its configs since they were read"
        )));
      }

      self.write(editor, self.tree.list.require(name)?, read, render)?;
    }

    Ok(())
  }

  /// Changes the settings of `item` from `read` to `render`.
  fn write(
    &self,
    editor: &mut LtxTreeEditor<'_>,
    item: &Item,
    read: &IconRenderConfig,
    render: &IconRenderConfig,
  ) -> XrfResult {
    if let ItemIconRender::Section { name } = &item.icon_render
      && let Some(held) = self.tree.configs.ltx.section(name)
      && self.is_whole(name)
      && self.find_other(item, name).is_none()
    {
      let keys: Vec<&str> = held.iter().map(|(key, _)| key).collect();

      return render
        .list_edits(read, &keys)
        .iter()
        .try_for_each(|(key, value)| editor.set(name, key, value));
    }

    let section: String = format!("icon_{}", item.section);
    let without: IconRenderConfig =
      IconRenderConfig::of_configs(&self.tree.configs.ltx, item, &|path| self.tree.find_shape(path))?;

    if let Some(held) = self.tree.configs.ltx.section(&section) {
      self.require_replaceable(item, held, &section, render)?;
    }

    editor.set(&item.section, ItemIconRender::KEY, &section)?;
    editor.set_section(&section, &item.section, &render.list_edits(&without, &[]))
  }

  /// Finds an item drawn by the section `render`, other than `item` and those that inherit the naming from it.
  fn find_other(&self, item: &Item, render: &str) -> Option<&Item> {
    self
      .tree
      .list
      .items
      .iter()
      .filter(|other| matches!(&other.icon_render, ItemIconRender::Section { name } if name == render))
      .find(|other| {
        let writer: &str = self
          .tree
          .configs
          .get_origin(&other.section, ItemIconRender::KEY)
          .and_then(LtxFieldOrigin::get_inherited_from)
          .unwrap_or(&other.section);

        writer != item.section
      })
  }

  /// Checks that the existing section `held` can be rewritten without losing anything: it draws only `item`, inherits
  /// no fields and holds only icon settings.
  fn require_replaceable(&self, item: &Item, held: &Section, name: &str, render: &IconRenderConfig) -> XrfResult {
    if let Some(other) = self.find_other(item, name) {
      return Err(XrfError::invalid(format!(
        "[{name}], which '{}' would be drawn by, draws '{}' already",
        item.section, other.section
      )));
    }

    if !self.is_whole(name) {
      return Err(XrfError::invalid(format!(
        "[{name}] inherits how it draws an icon, so it is left to be changed by hand"
      )));
    }

    render
      .clone()
      .apply(held.iter().filter(|(key, _)| !key.starts_with('$')))
      .map_err(|refusal| XrfError::invalid(format!("[{name}] is there already and draws no icon: {refusal}")))
  }

  /// Returns whether `section` inherits none of its fields.
  fn is_whole(&self, section: &str) -> bool {
    !self
      .tree
      .configs
      .provenance
      .iter_section(section)
      .any(|(_, origin)| origin.is_inherited())
  }
}
