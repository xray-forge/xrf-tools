use std::fs::File;
use std::io::Write;
use std::path::Path;

use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{UnpackedDirectory, format_path};
use xrf_ltx::DirectoryImportExport;

use crate::level::level_spawn_export::LevelSpawnExport;
use crate::level::level_spawn_file::LevelSpawnFile;
use crate::spawn_file::SpawnFile;
use crate::spawn_file_kind::SpawnFileKind;

/// A `.spawn` file in whichever of the two formats sharing the extension it is ([`SpawnFileKind`]).
#[derive(Clone, Debug)]
pub enum AnySpawnFile {
  Game(Box<SpawnFile>),
  Level(LevelSpawnFile),
}

impl AnySpawnFile {
  /// Reads a game spawn or a level spawn list from `path`, walking its top-level chunks once.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened or walked as chunks, a game spawn does not read, or the file is
  /// neither kind.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_named(
      ChunkReader::from_file(File::open(path.as_ref())?)?,
      &format_path(path.as_ref()).to_string(),
    )
  }

  /// Reads a game spawn or a level spawn list from bytes already in hand, as [`Self::read_from_path`] does a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes cannot be walked as chunks, a game spawn does not read, or they are neither kind.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_named(ChunkReader::from_vec(bytes)?, "it")
  }

  /// Writes the file back in its own format.
  ///
  /// # Errors
  ///
  /// Returns an error when the file holds what its format or the engine would refuse, or `writer` fails.
  pub fn write_to(&self, writer: &mut dyn Write) -> XrfResult {
    match self {
      Self::Game(file) => file.write_to(writer),
      Self::Level(file) => {
        let mut chunks: ChunkWriter = ChunkWriter::new();

        file.write(&mut chunks)?;

        Ok(writer.write_all(&chunks.buffer)?)
      }
    }
  }

  /// Imports the unpacked directory on disk at `path`, as [`Self::import`] does one in memory.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a directory or a file in it cannot be read, or for what [`Self::import`]
  /// refuses.
  pub fn import_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::import(&UnpackedDirectory::read_from_path(
      path.as_ref(),
      Self::is_unpacked_name,
    )?)
  }

  /// Whether `name`, in lower case, is a file either kind unpacks into.
  pub fn is_unpacked_name(name: &str) -> bool {
    SpawnFile::UNPACKED_FILE_NAMES.contains(&name) || name == LevelSpawnFile::UNPACKED_FILE_NAME
  }

  /// Imports an unpacked directory as the kind its files make it ([`SpawnFileKind::of_directory`]).
  ///
  /// # Errors
  ///
  /// Returns an error when the directory holds neither kind's files or both, or its files do not import.
  pub fn import(directory: &UnpackedDirectory) -> XrfResult<Self> {
    match SpawnFileKind::of_directory(directory)? {
      SpawnFileKind::Game => Ok(Self::Game(Box::new(SpawnFile::import(directory)?))),
      SpawnFileKind::Level => LevelSpawnFile::import(directory).map(Self::Level),
    }
  }

  /// Exports the file into `directory`, answering what a level list's export does.
  ///
  /// # Errors
  ///
  /// Returns an error when an object cannot be written as a record.
  pub fn export(&self, directory: &mut UnpackedDirectory) -> XrfResult<Option<LevelSpawnExport>> {
    match self {
      Self::Game(file) => file.export(directory).map(|()| None),
      Self::Level(file) => file.export(directory).map(Some),
    }
  }

  /// Reads the file of `reader`, walking its top-level chunks once, and calls it `name` where it is neither kind.
  fn read_named<D: ChunkDataSource>(mut reader: ChunkReader<D>, name: &str) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    match SpawnFileKind::of_chunks(&chunks) {
      SpawnFileKind::Game => Ok(Self::Game(Box::new(SpawnFile::read_from_chunks(&chunks)?))),
      SpawnFileKind::Level => LevelSpawnFile::read_from_chunks(chunks)
        .map(Self::Level)
        .map_err(|error| {
          XrfError::invalid(format!(
            "Expected a game spawn opening with its header chunk, or a level's spawn list of spawn packets: {name} is \
             neither, {error}"
          ))
        }),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use xrf_error::{XrfError, XrfResult};
  use xrf_fs::UnpackedDirectory;
  use xrf_ltx::DirectoryImportExport;
  use xrf_math::Vector3d;
  use xrf_testing::GeneratedResources;

  use super::AnySpawnFile;
  use crate::constants::NET_ACTION_SPAWN;
  use crate::fixtures::{EmptySpawnFile, LevelSpawnObjects};
  use crate::level::level_spawn_file::LevelSpawnFile;
  use crate::level::level_spawn_object::LevelSpawnObject;
  use crate::spawn_file::SpawnFile;

  #[test]
  fn reads_a_game_spawn_as_its_kind() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/game")?.join("all.spawn");

    EmptySpawnFile::build().write_to_path(&path)?;

    assert!(matches!(AnySpawnFile::read_from_path(&path)?, AnySpawnFile::Game(_)));

    Ok(())
  }

  #[test]
  fn reads_a_level_spawn_list_as_its_kind() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/level")?.join("level.spawn");
    let list: LevelSpawnFile = LevelSpawnFile {
      objects: vec![LevelSpawnObject {
        id: 0,
        net_action: NET_ACTION_SPAWN,
        section: String::from("graph_point"),
        name: String::from("fake_graph_point"),
        script_game_id: 0,
        script_rp: 0xFF,
        position: Vector3d::new(1.0, 2.0, 3.0),
        direction: Vector3d::ZERO,
        payload: vec![7; 12],
      }],
    };

    list.write_to_path(&path)?;

    let AnySpawnFile::Level(read) = AnySpawnFile::read_from_path(&path)? else {
      panic!("Expected a level's spawn list");
    };

    assert_eq!(read, list);

    Ok(())
  }

  #[test]
  fn refuses_a_file_of_neither_kind_naming_both() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/neither")?.join("container.spawn");

    // One chunk holding four bytes: a container, but neither a game spawn's header nor a spawn packet.
    fs::write(&path, [7, 0, 0, 0, 4, 0, 0, 0, 1, 2, 3, 4])?;

    let error: String = AnySpawnFile::read_from_path(&path)
      .expect_err("neither kind")
      .to_string();

    assert!(
      error.contains("Expected a game spawn") && error.contains("is neither"),
      "{error}"
    );

    Ok(())
  }

  // The empty spawn's graph holds no cross table, which the import must accept too.
  #[test]
  fn imports_a_game_spawns_directory_as_its_kind() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/root_directory")?;
    let spawn: SpawnFile = EmptySpawnFile::build();

    spawn.export_to_path(&path)?;

    let mut directory: UnpackedDirectory = UnpackedDirectory::default();

    spawn.export(&mut directory)?;

    assert!(
      directory
        .into_files()
        .into_keys()
        .eq(SpawnFile::UNPACKED_FILE_NAMES.map(String::from)),
      "the names a directory is read by are those it is written with"
    );

    let AnySpawnFile::Game(imported) = AnySpawnFile::import_from_path(&path)? else {
      panic!("Expected a game spawn");
    };
    let mut written: Vec<u8> = Vec::new();
    let mut rewritten: Vec<u8> = Vec::new();

    spawn.write_to(&mut written)?;
    imported.write_to(&mut rewritten)?;

    assert_eq!(rewritten, written);

    Ok(())
  }

  #[test]
  fn imports_a_level_spawn_lists_directory_as_its_kind() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/level_directory")?;
    let list: LevelSpawnFile = LevelSpawnFile {
      objects: vec![
        LevelSpawnObjects::bolt(0)?,
        LevelSpawnObjects::shadow_of_chernobyl_graph_point(1, "l04u_graph_point_0")?,
      ],
    };

    list.export_to_path(&path)?;

    let AnySpawnFile::Level(imported) = AnySpawnFile::import_from_path(&path)? else {
      panic!("Expected a level's spawn list");
    };

    assert_eq!(imported, list);

    Ok(())
  }

  #[test]
  fn refuses_a_directory_of_neither_kind_or_both_naming_what_each_holds() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/neither_directory")?;

    fs::write(path.join("notes.txt"), "unrelated")?;

    let neither: String = AnySpawnFile::import_from_path(&path)
      .expect_err("a directory of neither kind")
      .to_string();

    assert!(
      neither.contains("header.ltx") && neither.contains("level_spawns.ltx") && neither.contains("holds neither"),
      "{neither}"
    );

    EmptySpawnFile::build().export_to_path(&path)?;
    LevelSpawnFile { objects: Vec::new() }.export_to_path(&path)?;

    let both: String = AnySpawnFile::import_from_path(&path)
      .expect_err("a directory of both kinds")
      .to_string();

    assert!(both.contains("holds both"), "{both}");

    Ok(())
  }

  // A missing directory is an IO error, not a verdict on what it holds.
  #[test]
  fn answers_a_missing_directory_as_unread() -> XrfResult {
    let path: PathBuf = GeneratedResources::create_dir("any_spawn_file/missing_directory")?.join("absent");

    assert!(matches!(
      AnySpawnFile::import_from_path(&path),
      Err(XrfError::Io { .. })
    ));

    Ok(())
  }
}
