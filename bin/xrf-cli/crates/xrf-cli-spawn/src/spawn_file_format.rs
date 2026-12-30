use std::path::Path;

use xray_spawn::{AnySpawnFile, LevelSpawnExport};
use xrf_cli_core::command::CommandExample;
use xrf_cli_core::packed_file::PackedFileFormat;
use xrf_error::XrfResult;
use xrf_output::OutputOptions;

/// Spawn file format of the shared packed-file commands, for a game spawn or a level's spawn list.
///
/// The file or the unpacked directory decides the kind.
pub(crate) struct SpawnFileFormat;

impl PackedFileFormat for SpawnFileFormat {
  const NOUN: &'static str = "spawn file";
  const FILE_NAME: &'static str = "*.spawn";
  const READ_CHECK: &'static str = "spawn.read";
  const PACK_EXAMPLES: &'static [CommandExample] = &[CommandExample {
    about: "Pack a game spawn unpacked before",
    line: "xrf-cli xray-spawn pack ./all_spawn --dest ./gamedata/spawns/all.spawn --force",
  }];
  const UNPACK_EXAMPLES: &'static [CommandExample] = &[CommandExample {
    about: "Unpack a game spawn to edit it",
    line: "xrf-cli xray-spawn unpack ./gamedata/spawns/all.spawn --dest ./all_spawn",
  }];

  type File = AnySpawnFile;
  /// Number of objects written typed and verbatim, with the reasons, for a level's spawn list; `None` for a game spawn.
  type Unpacked = Option<LevelSpawnExport>;

  fn read(path: &Path) -> XrfResult<AnySpawnFile> {
    AnySpawnFile::read_from_path(&path)
  }

  fn import(path: &Path) -> XrfResult<AnySpawnFile> {
    AnySpawnFile::import_from_path(&path)
  }

  fn write(file: &AnySpawnFile, path: &Path) -> XrfResult {
    match file {
      AnySpawnFile::Game(file) => file.write_to_path(&path),
      AnySpawnFile::Level(file) => file.write_to_path(&path),
    }
  }

  fn export(file: &AnySpawnFile, path: &Path) -> XrfResult<Option<LevelSpawnExport>> {
    match file {
      AnySpawnFile::Game(file) => file.export_to_path(&path).map(|()| None),
      AnySpawnFile::Level(file) => file.export_to_path(&path).map(Some),
    }
  }

  fn print_unpacked(unpacked: &Option<LevelSpawnExport>, output: &OutputOptions) {
    let Some(export) = unpacked else {
      return;
    };

    xrf_output::info!(
      output,
      "Wrote {} objects typed and {} verbatim",
      export.typed_objects,
      export.sum_verbatim_objects()
    );

    for group in &export.verbatim_objects {
      xrf_output::warning!(output, "  {} written verbatim: {}", group.objects, group.reason);
    }
  }
}
