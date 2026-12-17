use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_archive_pack::{ArchivePackHeader, ArchivePackHeaderEntry, ArchiveVolumeExtension, ArchiveVolumeSettings};
use xrf_error::{XrfError, XrfResult};

use crate::ArchiveVolumeRequest;

/// The volume flags `archive pack` and `archive pack-patch` share, declared and read in one place so the two cannot
/// drift: `--dest`, `--name`, `--header`, `--store`, `--max-size`, `--oversized-volumes`, `--xdb`, `--xrfdb` and
/// `--force`.
pub(crate) struct ArchiveVolumeArguments;

impl ArchiveVolumeArguments {
  const DEST: &'static str = "dest";
  const NAME: &'static str = "name";
  /// A header entry, which a configuration file also carries.
  pub(crate) const HEADER: &'static str = "header";
  const STORE: &'static str = "store";
  const MAX_SIZE: &'static str = "max-size";
  const OVERSIZED: &'static str = "oversized-volumes";
  const XDB: &'static str = "xdb";
  const XRFDB: &'static str = "xrfdb";
  const FORCE: &'static str = "force";

  /// Declares the flags on `command`, the volumes named `default_name` unless `--name` says otherwise.
  pub(crate) fn declare(command: Command, default_name: &'static str) -> Command {
    command
      .arg(
        Arg::new(Self::DEST)
          .help("Directory the volumes are written to")
          .short('d')
          .long(Self::DEST)
          .default_value("packed")
          .value_parser(value_parser!(PathBuf)),
      )
      .arg(
        Arg::new(Self::NAME)
          .help("Base name of the volumes: <name>.db for one, <name>.db0, <name>.db1 and so on for several")
          .short('n')
          .long(Self::NAME)
          .default_value(default_name)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new(Self::HEADER)
          .help("Header entry written into the archive as <key>=<value>, repeatable, merged over the default header")
          .long(Self::HEADER)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new(Self::STORE)
          .help("Store every file as it is, compressing none")
          .long(Self::STORE)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::MAX_SIZE)
          .help(format!(
            "Maximum volume size in megabytes, from {} to {}; --xrfdb volumes have no maximum unless given one here",
            ArchiveVolumeSettings::VOLUME_SIZE_MIN / xrf_units::BYTES_PER_MEGABYTE,
            ArchiveVolumeSettings::VOLUME_SIZE_MAX / xrf_units::BYTES_PER_MEGABYTE
          ))
          .long(Self::MAX_SIZE)
          .value_parser(value_parser!(u64).range(1..)),
      )
      .arg(
        Arg::new(Self::OVERSIZED)
          .help(format!(
            "Let --max-size exceed {} MB, which only an engine fork that raised XRP_MAX_SIZE can mount",
            ArchiveVolumeSettings::VOLUME_SIZE_MAX / xrf_units::BYTES_PER_MEGABYTE
          ))
          .long(Self::OVERSIZED)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::XDB)
          .help("Write volumes with the xdb extension")
          .long(Self::XDB)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::XRFDB)
          .help("Write *.xrfdb volumes, compressed throughout, which the native game and these tools read and the engine does not")
          .long(Self::XRFDB)
          .conflicts_with_all([Self::XDB, Self::OVERSIZED])
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::FORCE)
          .help("Replace volumes of the same set the destination already holds")
          .short('f')
          .long(Self::FORCE)
          .action(ArgAction::SetTrue),
      )
  }

  /// The volumes the command was asked to write, its destination made absolute.
  ///
  /// # Errors
  ///
  /// Returns an error when the destination cannot be made absolute, a header entry is not `<key>=<value>`, or the
  /// volume size needs `--oversized-volumes`.
  pub(crate) fn of(matches: &ArgMatches) -> XrfResult<ArchiveVolumeRequest> {
    let is_oversized_allowed: bool = matches.get_flag(Self::OVERSIZED);
    let extension: Option<ArchiveVolumeExtension> = if matches.get_flag(Self::XRFDB) {
      Some(ArchiveVolumeExtension::Xrfdb)
    } else if matches.get_flag(Self::XDB) {
      Some(ArchiveVolumeExtension::Xdb)
    } else {
      None
    };

    Ok(ArchiveVolumeRequest {
      dest: xrf_fs::resolve_absolute_path(
        matches
          .get_one::<PathBuf>(Self::DEST)
          .expect("Expected the destination to default"),
      )?,
      name: matches
        .get_one::<String>(Self::NAME)
        .expect("Expected the volume name to default")
        .clone(),
      header: matches
        .get_many::<String>(Self::HEADER)
        .map(|entries| {
          entries
            .map(|entry| ArchivePackHeaderEntry::parse(entry))
            .collect::<XrfResult<Vec<_>>>()
        })
        .transpose()?
        // Merged over the defaults: naming one key on a command line is adding it, and the two the engine reads
        // unconditionally are the ones nobody retypes.
        .map(|entries| ArchivePackHeader::default().with_overrides(&entries)),
      is_stored: matches.get_flag(Self::STORE),
      extension,
      max_volume_size: Self::parse_volume_size(
        matches,
        is_oversized_allowed || extension == Some(ArchiveVolumeExtension::Xrfdb),
      )?,
      is_oversized_allowed,
      is_forced: matches.get_flag(Self::FORCE),
    })
  }

  /// The volume cap asked for, in bytes; none where `--max-size` was not given. `is_unbounded` where the engine's own
  /// maximum does not hold.
  fn parse_volume_size(matches: &ArgMatches, is_unbounded: bool) -> XrfResult<Option<u64>> {
    let Some(megabytes) = matches.get_one::<u64>(Self::MAX_SIZE) else {
      return Ok(None);
    };

    // In megabytes, matching the `-max_size` unit of xrCompress.
    let size: u64 = xrf_units::megabytes_to_bytes(*megabytes);

    // Asked here as well as in the configuration, so the refusal can name the flag that lifts it. The configuration
    // refuses the same size regardless; this is the surface's own wording, not its own rule.
    if size > ArchiveVolumeSettings::VOLUME_SIZE_MAX && !is_unbounded {
      return Err(XrfError::invalid(format!(
        "Volume size {} is past the {} MB the engine mounts. Pass --oversized-volumes to publish volumes only a fork \
         that raised XRP_MAX_SIZE can open.",
        xrf_units::format_bytes(size),
        ArchiveVolumeSettings::VOLUME_SIZE_MAX / xrf_units::BYTES_PER_MEGABYTE
      )));
    }

    Ok(Some(size))
  }
}
