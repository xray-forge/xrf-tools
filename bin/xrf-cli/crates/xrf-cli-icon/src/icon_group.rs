use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `icon` domain.
pub struct IconGroup;

impl IconGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "icon",
      label: "Icon",
      about: "Render inventory icons from models",
      category: Some(CommandCategory::Assets),
      commands: vec![
        crate::render::RenderCommand::new_box(),
        crate::render_items::RenderItemsCommand::new_box(),
        crate::render_sheet::RenderSheetCommand::new_box(),
      ],
    }
  }
}
