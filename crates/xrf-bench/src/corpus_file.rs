use std::path::PathBuf;

/// One real file a bench reads beside its synthetic inputs.
pub struct CorpusFile {
  pub path: PathBuf,
  pub bytes: Vec<u8>,
}
