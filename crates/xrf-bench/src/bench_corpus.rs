#![expect(
  clippy::print_stdout,
  reason = "a bench says on the console which inputs its figures come from"
)]

use std::env;
use std::path::{Path, PathBuf};

use crate::corpus_file::CorpusFile;

/// Real files a bench measures beside its synthetic inputs, where they behave differently.
pub struct BenchCorpus;

impl BenchCorpus {
  /// Names the directory searched for real files. Unset, only synthetic inputs run, so a machine without an
  /// installation runs every bench.
  pub const VARIABLE: &'static str = "XRF_BENCH_CORPUS";

  /// Reads every file below the corpus directory whose path `accepts` takes, in path order; nothing where no corpus is
  /// named, saying so on the console.
  pub fn read_files(accepts: impl Fn(&Path) -> bool) -> Vec<CorpusFile> {
    let Some(root) = env::var_os(Self::VARIABLE).map(PathBuf::from) else {
      println!("{} is unset, so only the synthetic inputs run", Self::VARIABLE);

      return Vec::new();
    };
    let files: Vec<CorpusFile> = Self::read_tree(&root, accepts);

    if files.is_empty() {
      println!(
        "{} names {}, which holds no file this bench reads",
        Self::VARIABLE,
        root.display()
      );
    }

    files
  }

  /// Every readable file below `root` whose path `accepts` takes, in path order.
  fn read_tree(root: &Path, accepts: impl Fn(&Path) -> bool) -> Vec<CorpusFile> {
    let mut files: Vec<CorpusFile> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(directory) = pending.pop() {
      let Ok(entries) = xrf_fs::read_dir(&directory) else {
        continue;
      };

      for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
          pending.push(path);
        } else if accepts(&path)
          && let Ok(bytes) = xrf_fs::read(&path)
        {
          files.push(CorpusFile { path, bytes });
        }
      }
    }

    files.sort_by(|first, second| first.path.cmp(&second.path));
    files
  }
}

#[cfg(test)]
mod tests {
  use std::io::Result as IoResult;

  use xrf_testing::GeneratedTree;

  use super::BenchCorpus;

  #[test]
  fn reads_the_accepted_files_at_any_depth_in_path_order() -> IoResult<()> {
    let tree: GeneratedTree = GeneratedTree::create("bench_corpus/read")?;

    tree.write("b.ltx", "second")?;
    tree.write("a\\deep\\c.ltx", "first")?;
    tree.write("a\\deep\\c.xml", "left out")?;

    let files: Vec<(String, Vec<u8>)> =
      BenchCorpus::read_tree(tree.get_root(), |path| path.extension().is_some_and(|it| it == "ltx"))
        .into_iter()
        .map(|file| {
          (
            file
              .path
              .file_name()
              .map(|name| name.to_string_lossy().into_owned())
              .unwrap_or_default(),
            file.bytes,
          )
        })
        .collect();

    assert_eq!(
      files,
      [
        (String::from("c.ltx"), b"first".to_vec()),
        (String::from("b.ltx"), b"second".to_vec())
      ]
    );

    Ok(())
  }
}
