/// Place of a pushed value in the upload ring this frame: its dynamic offset and size in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UploadSlice {
  pub offset: u32,
  pub size: u32,
}
