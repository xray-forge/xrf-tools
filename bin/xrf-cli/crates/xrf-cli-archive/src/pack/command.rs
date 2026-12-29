use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_archive::ArchiveVolumeFormat;
use xrf_archive_pack::{
  ArchivePackConfig, ArchivePackDirectory, ArchivePackOptions, ArchivePackPrinter, ArchivePackResult, ArchivePacker,
  ArchiveVolumeExtension, ArchiveVolumeSettings,
};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandExample, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::{ArchiveVolumeArguments, ArchiveVolumeRequest};

/// Options a configuration file also sets, so clap refuses them beside `--config`.
const SELECTION_ARGUMENTS: [&str; 7] = [
  "include-file",
  "include-directory",
  "include-directory-shallow",
  "exclude-directory",
  "exclude-directory-shallow",
  "exclude-extension",
  ArchiveVolumeArguments::HEADER,
];

#[derive(Default)]
pub(crate) struct PackCommand;

impl GenericCommand for PackCommand {
  fn operation(&self) -> &'static str {
    "pack"
  }

  fn input(&self) -> CommandInput {
    CommandInput::path("Directory to pack, normally a gamedata root")
  }

  fn list_examples(&self) -> &'static [CommandExample] {
    &[
      CommandExample {
        about: "Pack a gamedata directory",
        line: "xrf-cli archive pack ./gamedata --dest ./db --name gamedata",
      },
      CommandExample {
        about: "Pack only the configs and spawns",
        line: "xrf-cli archive pack ./gamedata --dest ./db --name configs --include-directory configs --include-directory spawns",
      },
    ]
  }

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Pack a directory into *.db, *.xdb or *.xrfdb archive volumes")
      .arg(
        Arg::new("config")
          .help("Path to the packing configuration (*.ltx or *.json), which describes what to include")
          .long("config")
          .required(false)
          .conflicts_with_all(SELECTION_ARGUMENTS)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("include-file")
          .help("File to pack, relative to the source. Repeatable")
          .long("include-file")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("include-directory")
          .help("Directory to pack with everything below it, relative to the source. Repeatable")
          .long("include-directory")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("include-directory-shallow")
          .help("Directory whose own files are packed and whose subdirectories are only listed. Repeatable")
          .long("include-directory-shallow")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-directory")
          .help("Directory to leave out with everything below it. Repeatable")
          .long("exclude-directory")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-directory-shallow")
          .help("Directory to leave out while its contents are still packed. Repeatable")
          .long("exclude-directory-shallow")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-extension")
          .help("Extension pattern of files to leave out, such as *.txt. Repeatable")
          .long("exclude-extension")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("no-skip-list")
          .help(
            "Pack the files that are left out by default: editor and source leftovers, and textures the original games \
              do not need, such as terrain",
          )
          .long("no-skip-list")
          .required(false)
          .action(ArgAction::SetTrue),
      );

    ArchiveVolumeArguments::declare(command, "gamedata")
  }

  fn execute(&self, matches: &ArgMatches, context: &mut CommandContext) -> CommandResult {
    let path: PathBuf = xrf_fs::resolve_absolute_path(InputArgument::of(matches))?;
    let volumes: ArchiveVolumeRequest = ArchiveVolumeArguments::of(matches)?;
    let destination: &PathBuf = &volumes.dest;
    let output: OutputOptions = context.get_output().clone();

    let mut config: ArchivePackConfig = ArchivePackConfig::new(&path, destination, &volumes.name);

    // clap refuses `--config` beside a selection option, so only one of them supplies the selection. The run options
    // below apply over either.
    if let Some(path) = matches.get_one::<PathBuf>("config") {
      xrf_output::info!(output, "Pack config: {}", format_path(path));

      config = config.with_config_file(path)?;
    } else {
      config = Self::with_selection_arguments(config, matches);
    }

    if matches.get_flag("no-skip-list") {
      config.is_with_skip_list = false;
    }

    config.volume_settings = volumes.apply_to(config.volume_settings)?;

    xrf_output::info!(output, "Pack source: {}", format_path(&path));
    xrf_output::info!(output, "Pack destination: {}", format_path(destination));

    let settings: &ArchiveVolumeSettings = &config.volume_settings;

    if settings.volume_extension.get_format() == ArchiveVolumeFormat::Db
      && let Some(maximum) = settings.get_volume_cap()
      && maximum > ArchiveVolumeSettings::VOLUME_SIZE_MAX
    {
      xrf_output::warning!(
        output,
        "Volumes are capped at {}, past the {} MB no unmodified engine mounts. These volumes load only in \
         a fork that raised XRP_MAX_SIZE.",
        xrf_units::format_bytes(maximum),
        ArchiveVolumeSettings::VOLUME_SIZE_MAX / xrf_units::BYTES_PER_MEGABYTE
      );
    }

    // The engine takes a headerless volume not named `xdb` for an encrypted Shadow of Chernobyl archive and decrypts it
    // into garbage.
    if settings.header.is_none() && settings.volume_extension == ArchiveVolumeExtension::Db {
      xrf_output::warning!(
        output,
        "No [header] section configured: the engine will read these volumes as encrypted ShoC archives. \
         Supply a header naming an entry_point, with --header or in --config, or pass --xdb."
      );
    }

    ArchiveVolumeRequest::warn_of_unstored_header(&output, settings);

    let is_forced: bool = volumes.is_forced;

    // The pack refuses the same destination; checking here lets the error name the flag that allows it.
    if !is_forced {
      let published: Vec<PathBuf> = ArchivePacker::list_published_volumes(&config)?;

      if !published.is_empty() {
        return Err(
          XrfError::invalid(format!(
            "Destination '{}' already holds {} volume(s) of '{}'. Packing replaces them and cannot put them back if it \
           fails partway: move them aside, or pass --force to overwrite them.",
            format_path(destination),
            published.len(),
            config.single_volume_name()
          ))
          .into(),
        );
      }
    }

    // Decisions are printed at verbose level as they are made, so the log of a run that stops names the volume and the
    // last entry it reached.
    let result: ArchivePackResult = ArchivePacker::pack_opt(
      &config,
      ArchivePackOptions::default()
        .with_listener(ArchivePackPrinter::new_listener(&output))
        .with_force(is_forced),
    )?;

    for volume in &result.volumes {
      xrf_output::info!(output, "Wrote {}", format_path(volume));
    }

    xrf_output::success!(
      output,
      "Packed {} file(s) into {} volume(s) in {}",
      result.files_total,
      result.volumes.len(),
      xrf_units::format_duration(result.duration),
    );

    xrf_output::info!(
      output,
      "Phases: {} collecting, {} writing, {} finalizing",
      xrf_units::format_duration(result.collect_duration),
      xrf_units::format_duration(result.write_duration),
      xrf_units::format_duration(result.finalize_duration),
    );

    xrf_output::info!(
      output,
      "Summary: {} compressed, {} stored, {} aliased, {} skipped",
      result.files_compressed,
      result.files_stored,
      result.files_aliased,
      result.files_skipped,
    );

    if result.textures_skipped > 0 {
      xrf_output::warning!(
        output,
        "The skip list left out {} texture(s), which a mod may need. --verbose names them, and --no-skip-list packs \
         them.",
        result.textures_skipped
      );
    }

    let (size_source, size_written): (String, String) =
      xrf_units::format_bytes_pair(result.size_source, result.size_written);

    xrf_output::info!(output, "Size: {size_source} source, {size_written} written");

    // Taken from the result, so the terminal and the report agree.
    xrf_output::info!(output, "Speed: {}/s", xrf_units::format_bytes(result.speed));

    context.set_result(|| &result)?;

    Ok(())
  }
}

impl PackCommand {
  /// Applies the selection options of the command line to `config`.
  ///
  /// Recursive and shallow directories arrive as two lists, which loses their relative order. The written volume does
  /// not depend on it, because registration sorts every row by engine name.
  fn with_selection_arguments(mut config: ArchivePackConfig, matches: &ArgMatches) -> ArchivePackConfig {
    if let Some(files) = matches.get_many::<String>("include-file") {
      config.include_files = files.cloned().collect();
    }

    if let Some(directories) = Self::collect_directories(matches, "include-directory", "include-directory-shallow") {
      config.include_directories = directories;
    }

    if let Some(directories) = Self::collect_directories(matches, "exclude-directory", "exclude-directory-shallow") {
      config.exclude_directories = directories;
    }

    if let Some(extensions) = matches.get_many::<String>("exclude-extension") {
      config.exclude_extensions = extensions.cloned().collect();
    }

    config
  }

  /// Reads one kind of directory rule from its recursive and shallow options, or returns `None` without either.
  ///
  /// `is_recursive` makes an included directory take everything below it, and an excluded one cover everything below it
  /// rather than its own name alone.
  fn collect_directories(matches: &ArgMatches, recursive: &str, shallow: &str) -> Option<Vec<ArchivePackDirectory>> {
    let sources: [(&str, bool); 2] = [(recursive, true), (shallow, false)];

    if sources
      .iter()
      .all(|(argument, _)| matches.get_many::<String>(argument).is_none())
    {
      return None;
    }

    Some(
      sources
        .into_iter()
        .flat_map(|(argument, is_recursive)| {
          matches
            .get_many::<String>(argument)
            .into_iter()
            .flatten()
            .map(move |path| ArchivePackDirectory {
              path: path.clone(),
              is_recursive,
            })
        })
        .collect(),
    )
  }
}
