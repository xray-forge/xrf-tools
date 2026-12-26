use std::path::PathBuf;

/// Real file of a bench corpus.
pub struct CorpusFile {
  pub path: PathBuf,
  pub bytes: Vec<u8>,
}
