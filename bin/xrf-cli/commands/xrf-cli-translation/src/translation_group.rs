use xrf_cli_core::command::{CommandGroup, GenericCommand};

/// The `translation` domain and the operations it exposes.
pub struct TranslationGroup;

impl TranslationGroup {
  /// The group, as dispatch and `docs generate` register it.
  pub fn declare() -> CommandGroup {
    CommandGroup {
      slug: "translation",
      label: "Translation",
      about: "Translation file tools",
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
