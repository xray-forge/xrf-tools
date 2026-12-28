use xrf_cli_core::command::{CommandCategory, CommandGroup, GenericCommand};

/// Command group of the `translation` domain.
pub struct TranslationGroup;

impl TranslationGroup {
  /// Returns the group with its commands.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "translation",
      label: "Translation",
      about: "Create, convert, build, format and check translations",
      category: Some(CommandCategory::Configs),
      commands: vec![
        crate::build::BuildCommand::new_box(),
        crate::format::FormatCommand::new_box(),
        crate::initialize::InitializeCommand::new_box(),
        crate::parse::ParseCommand::new_box(),
        crate::verify::VerifyCommand::new_box(),
      ],
    }
  }
}
