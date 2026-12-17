use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_archive::ArchiveVolumeFormat;
use xrf_archive_pack::{
  ArchivePackConfig, ArchivePackDirectory, ArchivePackOptions, ArchivePackPrinter, ArchivePackResult, ArchivePacker,
  ArchiveVolumeExtension, ArchiveVolumeSettings,
};
use xrf_cli_core::arguments::InputArgument;
use xrf_cli_core::command::{CommandContext, CommandInput, CommandResult, GenericCommand};
use xrf_error::XrfError;
use xrf_fs::format_path;
use xrf_output::OutputOptions;

use crate::{ArchiveVolumeArguments, ArchiveVolumeRequest};

/// The options that name the selection rules directly, which a configuration file also carries.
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

  fn declare(&self, command: Command) -> Command {
    let command: Command = command
      .about("Pack a directory into *.db, *.xdb or *.xrfdb archive volumes")
      .arg(
        Arg::new("config")
          .help("Path to a packing configuration describing what to include, as *.ltx or *.json")
          .long("config")
          .required(false)
          .conflicts_with_all(SELECTION_ARGUMENTS)
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new("include-file")
          .help("File to pack, named relative to the source, repeatable")
          .long("include-file")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("include-directory")
          .help("Directory to pack with everything below it, relative to the source, repeatable")
          .long("include-directory")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("include-directory-shallow")
          .help("Directory whose own files are packed while its subdirectories only get listed, repeatable")
          .long("include-directory-shallow")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-directory")
          .help("Directory to leave out along with everything below it, repeatable")
          .long("exclude-directory")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-directory-shallow")
          .help("Directory to leave out while its contents still pack, repeatable")
          .long("exclude-directory-shallow")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("exclude-extension")
          .help("Extension pattern that keeps a file out, such as *.txt, repeatable")
          .long("exclude-extension")
          .required(false)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new("no-skip-list")
          .help("Keep editor and source leftovers the engine build normally drops")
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

    // One selection source or the other, never both: clap refuses `--config` beside a selection option, so whichever
    // is present supplies the whole selection. The run options below still layer over either.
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

    // A headerless archive is not neutral to the engine: unless it is named `xdb`, the loader assumes it
    // is an encrypted Shadow of Chernobyl archive and decrypts it into nonsense.
    if settings.header.is_none() && settings.volume_extension == ArchiveVolumeExtension::Db {
      xrf_output::warning!(
        output,
        "No [header] section configured: the engine will read these volumes as encrypted ShoC archives. \
         Supply a header naming an entry_point, with --header or in --config, or pass --xdb."
      );
    }

    ArchiveVolumeRequest::warn_of_unstored_header(&output, settings);

    let is_forced: bool = volumes.is_forced;

    // Asked here as well as inside the pack, so the refusal can name the flag that lifts it. Packing refuses the same
    // destination regardless; this is the surface's own wording, not its own rule.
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

    // Each decision is printed at verbose level as the packer makes it: a log of a run that stops is then already
    // naming the volume and the last entry it reached.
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

    let (size_source, size_written): (String, String) =
      xrf_units::format_bytes_pair(result.size_source, result.size_written);

    xrf_output::info!(output, "Size: {size_source} source, {size_written} written");

    // Read off the result rather than divided here, so the terminal and the report cannot disagree on it.
    xrf_output::info!(output, "Speed: {}/s", xrf_units::format_bytes(result.speed));

    context.set_result(|| &result)?;

    Ok(())
  }
}

impl PackCommand {
  /// Apply the selection rules named on the command line.
  ///
  /// The direct half of what a configuration file carries, for a caller that already holds the values and has no use
  /// for a file between them. `--config` refuses to appear beside these, so whichever mode is in play supplies the
  /// whole selection rather than layering over the other.
  ///
  /// Recursive and shallow entries of one kind arrive as two lists rather than interleaved, which the archive cannot
  /// tell apart: registration keys every row by engine name and sorts it, so the volume a run writes does not depend
  /// on the order its directories were named in.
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

  /// Read one kind of directory rule from its recursive and shallow options, or nothing when neither was given.
  ///
  /// Answers `None` rather than an empty list so a run that names no directories leaves the configuration's own alone,
  /// the way every other field here does. The two are the same today, since a fresh configuration selects nothing, and
  /// would stop being the same the moment a default did.
  ///
  /// The flag stores `is_recursive`, which the packer reads differently on each side: an included directory takes
  /// everything below it, while an excluded one covers everything below it rather than only the name it gives. The
  /// two options exist so neither meaning has to be spelled into a value.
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
