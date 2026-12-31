use xrf_cli_archive::ArchiveGroup;
use xrf_cli_core::command::CommandGroup;
use xrf_cli_crash::CrashGroup;
use xrf_cli_dds::DdsGroup;
use xrf_cli_dialog::DialogGroup;
use xrf_cli_externs::ExternsGroup;
use xrf_cli_icon::IconGroup;
use xrf_cli_level::LevelGroup;
use xrf_cli_ltx::LtxGroup;
use xrf_cli_model::ModelGroup;
use xrf_cli_sound::SoundGroup;
use xrf_cli_sprite::SpriteGroup;
use xrf_cli_translation::TranslationGroup;
use xrf_cli_xray_gamedata::GamedataGroup;
use xrf_cli_xray_gamemtl::GameMtlGroup;
use xrf_cli_xray_level::LevelGroup as XrayLevelGroup;
use xrf_cli_xray_object::ObjectGroup;
use xrf_cli_xray_ogf::OgfGroup;
use xrf_cli_xray_omf::OmfGroup;
use xrf_cli_xray_particle::ParticleGroup;
use xrf_cli_xray_spawn::SpawnGroup;
use xrf_cli_xray_thm::ThmGroup;

use crate::docs::DocsGroup;

/// Every domain of the binary.
pub(crate) struct CommandRegistry;

impl CommandRegistry {
  /// Returns every CLI domain with its operations, in help order, for dispatch and `docs describe`.
  pub(crate) fn list_all() -> Vec<CommandGroup> {
    vec![
      ArchiveGroup::declare(),
      CrashGroup::declare(),
      DdsGroup::declare(),
      DialogGroup::declare(),
      DocsGroup::declare(),
      ExternsGroup::declare(),
      IconGroup::declare(),
      LevelGroup::declare(),
      LtxGroup::declare(),
      ModelGroup::declare(),
      SoundGroup::declare(),
      SpriteGroup::declare(),
      TranslationGroup::declare(),
      GamedataGroup::declare(),
      GameMtlGroup::declare(),
      XrayLevelGroup::declare(),
      ObjectGroup::declare(),
      OgfGroup::declare(),
      OmfGroup::declare(),
      ParticleGroup::declare(),
      SpawnGroup::declare(),
      ThmGroup::declare(),
    ]
  }
}

#[cfg(test)]
mod tests {
  use clap::{Arg, Command};
  use xrf_cli_core::arguments::{InputArgument, ReportingArguments};
  use xrf_cli_core::command::CommandInput;
  use xrf_collections::HashSet;

  use crate::command_registry::CommandRegistry;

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
  fn every_example_runs_its_own_command() {
    for group in CommandRegistry::list_all() {
      for command in &group.commands {
        for example in command.list_examples() {
          let words: Vec<&str> = example.line.split_whitespace().collect();

          assert!(
            words.starts_with(&["xrf-cli", group.slug, command.operation()]),
            "'{}' is an example of '{} {}'",
            example.line,
            group.slug,
            command.operation()
          );
          assert!(
            !example.line.contains(['"', '\'']),
            "'{}' quotes an argument",
            example.line
          );

          if let Err(error) = ReportingArguments::declare(command.init()).try_get_matches_from(&words[2..]) {
            panic!("'{}' does not parse: {error}", example.line);
          }
        }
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
