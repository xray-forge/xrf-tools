use xrf_cli_archive::ArchiveGroup;
use xrf_cli_core::command::CommandGroup;
use xrf_cli_dds::DdsGroup;
use xrf_cli_dialog::DialogGroup;
use xrf_cli_externs::ExternsGroup;
use xrf_cli_gamedata::GamedataGroup;
use xrf_cli_gamemtl::GameMtlGroup;
use xrf_cli_icon::IconGroup;
use xrf_cli_level::LevelGroup;
use xrf_cli_ltx::LtxGroup;
use xrf_cli_object::ObjectGroup;
use xrf_cli_ogf::OgfGroup;
use xrf_cli_omf::OmfGroup;
use xrf_cli_particle::ParticleGroup;
use xrf_cli_spawn::SpawnGroup;
use xrf_cli_sprite::SpriteGroup;
use xrf_cli_thm::ThmGroup;
use xrf_cli_translation::TranslationGroup;

use crate::docs::DocsGroup;

/// The domains the binary is assembled from.
pub(crate) struct CommandRegistry;

impl CommandRegistry {
  /// Every public CLI domain, each declaring its own operations, for dispatch and for `docs generate`.
  pub(crate) fn list_all() -> Vec<CommandGroup> {
    vec![
      ArchiveGroup::declare(),
      DdsGroup::declare(),
      DialogGroup::declare(),
      DocsGroup::declare(),
      ExternsGroup::declare(),
      GamedataGroup::declare(),
      GameMtlGroup::declare(),
      IconGroup::declare(),
      LevelGroup::declare(),
      LtxGroup::declare(),
      ObjectGroup::declare(),
      OgfGroup::declare(),
      OmfGroup::declare(),
      ParticleGroup::declare(),
      SpawnGroup::declare(),
      SpriteGroup::declare(),
      ThmGroup::declare(),
      TranslationGroup::declare(),
    ]
  }
}

#[cfg(test)]
mod tests {
  use clap::{Arg, Command};
  use xrf_cli_core::arguments::InputArgument;
  use xrf_cli_core::command::CommandInput;
  use xrf_collections::HashSet;

  use crate::command_registry::CommandRegistry;

  /// What a command reads is its one positional, present exactly when it states an input, and nothing names it
  /// `-p/--path`.
  #[test]
  fn every_command_reads_its_input_positionally() {
    for group in CommandRegistry::list_all() {
      for command in &group.commands {
        let declared: Command = command.init();
        let name: String = format!("{} {}", group.slug, command.operation());
        let positionals: Vec<&Arg> = declared.get_positionals().collect();

        assert!(positionals.len() <= 1, "'{name}' declares more than one positional");
        assert_eq!(
          positionals.is_empty(),
          command.input() == CommandInput::None,
          "'{name}' declares a positional its stated input does not account for"
        );
        assert!(
          positionals
            .iter()
            .all(|argument| argument.get_id() == InputArgument::ID),
          "'{name}' declares a positional that is not its input"
        );
        assert!(
          declared
            .get_arguments()
            .all(|argument| argument.get_long() != Some("path") && argument.get_short() != Some('p')),
          "'{name}' still names an input with -p/--path"
        );
      }
    }
  }

  #[test]
  fn registered_domain_slugs_are_unique() {
    let mut slugs = HashSet::new();

    for group in CommandRegistry::list_all() {
      assert!(slugs.insert(group.slug), "Duplicated domain slug '{}'", group.slug);
    }
  }

  #[test]
  fn registered_operation_slugs_are_unique_within_each_domain() {
    for group in CommandRegistry::list_all() {
      let mut operations = HashSet::new();

      for command in group.commands {
        assert!(
          operations.insert(command.operation()),
          "Duplicated operation '{}' in '{}'",
          command.operation(),
          group.slug
        );
      }
    }
  }
}
