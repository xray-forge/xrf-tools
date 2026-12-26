use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_archive_pack::{ArchivePackHeader, ArchivePackHeaderEntry, ArchiveVolumeExtension, ArchiveVolumeSettings};
use xrf_error::{XrfError, XrfResult};

use crate::ArchiveVolumeRequest;

/// Volume flags shared by `archive pack` and `archive pack-patch`: `--dest`, `--name`, `--header`, `--store`,
/// `--max-size`, `--oversized-volumes`, `--xdb`, `--xrfdb` and `--force`.
pub(crate) struct ArchiveVolumeArguments;

impl ArchiveVolumeArguments {
  const DEST: &'static str = "dest";
  const NAME: &'static str = "name";
  /// Header entries, which a configuration file can also set.
  pub(crate) const HEADER: &'static str = "header";
  const STORE: &'static str = "store";
  const MAX_SIZE: &'static str = "max-size";
  const OVERSIZED: &'static str = "oversized-volumes";
  const XDB: &'static str = "xdb";
  const XRFDB: &'static str = "xrfdb";
  const FORCE: &'static str = "force";

  /// Declares the flags on `command`, with `default_name` as the default of `--name`.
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
          .help("Base name of the volumes. One volume is <name>.db, several are <name>.db0, <name>.db1 and so on")
          .short('n')
          .long(Self::NAME)
          .default_value(default_name)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new(Self::HEADER)
          .help("Header entry to write into the archive as <key>=<value>, merged over the default header. Repeatable")
          .long(Self::HEADER)
          .action(ArgAction::Append)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new(Self::STORE)
          .help("Store every file uncompressed")
          .long(Self::STORE)
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::MAX_SIZE)
          .help(format!(
            "Maximum volume size in megabytes, from {} to {}. Volumes written with --xrfdb have no maximum by default",
            ArchiveVolumeSettings::VOLUME_SIZE_MIN / xrf_units::BYTES_PER_MEGABYTE,
            ArchiveVolumeSettings::VOLUME_SIZE_MAX / xrf_units::BYTES_PER_MEGABYTE
          ))
          .long(Self::MAX_SIZE)
          .value_parser(value_parser!(u64).range(1..)),
      )
      .arg(
        Arg::new(Self::OVERSIZED)
          .help(format!(
            "Allow --max-size above {} MB. Only an engine fork with a raised XRP_MAX_SIZE can mount such volumes",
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
          .help(
            "Write *.xrfdb volumes, which are always compressed. The native game and these tools read them, X-Ray \
            engines do not",
          )
          .long(Self::XRFDB)
          .conflicts_with_all([Self::XDB, Self::OVERSIZED])
          .action(ArgAction::SetTrue),
      )
      .arg(
        Arg::new(Self::FORCE)
          .help("Replace volumes of the same set that already exist in the destination")
          .short('f')
          .long(Self::FORCE)
          .action(ArgAction::SetTrue),
      )
  }

  /// Reads the requested volumes, making their destination absolute.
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
        // Merged over the default header, so naming one key keeps the two the engine reads unconditionally.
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

  /// Returns the volume cap in bytes, or `None` without `--max-size`; `is_unbounded` lifts the engine's maximum.
  fn parse_volume_size(matches: &ArgMatches, is_unbounded: bool) -> XrfResult<Option<u64>> {
    let Some(megabytes) = matches.get_one::<u64>(Self::MAX_SIZE) else {
      return Ok(None);
    };

    // In megabytes, like the `-max_size` option of xrCompress.
    let size: u64 = xrf_units::megabytes_to_bytes(*megabytes);

    // The configuration refuses this size too; checking here lets the error name the flag that lifts it.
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
