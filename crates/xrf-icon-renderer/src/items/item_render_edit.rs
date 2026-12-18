use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_item::{Item, ItemIconRender};
use xrf_ltx::{LtxFieldOrigin, Section};
use xrf_ltx_project::LtxTreeEditor;

use crate::items::{ItemRenderChange, ItemTree};
use crate::settings::IconRenderConfig;

/// Writing how items are drawn into the configs of their tree: for each a section saying it, and the item naming that
/// section.
///
/// The section is the one the item names already where no other item is drawn by it, else one of the item's own beside
/// it (`icon_<item>`), so an item is never changed with another. Only those that inherit its naming a section follow it,
/// unless they are given a render of their own, which takes them apart. A section is given only the fields it reads
/// otherwise, each in its line where it has one; one of the item's own holds only what differs from how the item is
/// drawn without it.
pub struct ItemRenderEdit<'a> {
  tree: &'a ItemTree,
}

impl<'a> ItemRenderEdit<'a> {
  /// Writes into the configs of `tree`.
  pub fn new(tree: &'a ItemTree) -> Self {
    Self { tree }
  }

  /// Has `editor` write every one of `changes`, in that order.
  ///
  /// # Errors
  ///
  /// Returns an error naming the item when there is none of that name or it is changed twice, when its configs no
  /// longer say what was read of them, and when the section it would be drawn by draws another item or is of something
  /// else.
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

  /// Has `editor` make `item`, drawn as `read` now, drawn as `render`.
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

  /// Another item the section `render` draws, beside `item` and those that inherit its naming it.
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

  /// Requires `held`, a section named `name` already, to be one that draws `item` alone and to say all it says itself,
  /// so making it say what `render` does loses nothing else and is read back whole.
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

  /// Whether `section` writes every field it holds itself, inheriting none.
  fn is_whole(&self, section: &str) -> bool {
    !self
      .tree
      .configs
      .provenance
      .iter_section(section)
      .any(|(_, origin)| origin.is_inherited())
  }
}
