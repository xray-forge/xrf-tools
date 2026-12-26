use xrf_dds::DdsEncodeCandidate;
use xrf_editor_core::content::ContentId;

/// Encoded candidate, with the id of its file's bytes in the content store.
pub(crate) struct TextureEncode {
  pub candidate: DdsEncodeCandidate,
  pub content: ContentId,
}
