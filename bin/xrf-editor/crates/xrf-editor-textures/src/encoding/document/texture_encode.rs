use xrf_dds::DdsEncodeCandidate;
use xrf_editor_core::content::ContentId;

/// One encode a weighing made, by the id its file's bytes are held under in the store.
pub(crate) struct TextureEncode {
  pub candidate: DdsEncodeCandidate,
  pub content: ContentId,
}
