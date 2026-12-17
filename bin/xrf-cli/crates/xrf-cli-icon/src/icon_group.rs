use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `icon` domain and the operations it exposes.
pub struct IconGroup;

impl IconGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "icon",
      label: "Icon",
      about: "Inventory icon rendering tools",
      commands: vec![
        crate::render::RenderCommand::new_box(),
        crate::render_items::RenderItemsCommand::new_box(),
        crate::render_sheet::RenderSheetCommand::new_box(),
      ],
    }
  }
}
