use serde::Serialize;
use xray_thm::{ThmFile, ThmGroupFile, ThmObjectFile, ThmSoundFile};

/// Report of `xray-thm info`: the kind of thumbnail, and its content as `xray-thm` reads it under `file`.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "file", rename_all = "camelCase")]
pub(crate) enum ThmInfoReport {
  Texture(ThmFile),
  Object(ThmObjectFile),
  Group(ThmGroupFile),
  Sound(ThmSoundFile),
}
