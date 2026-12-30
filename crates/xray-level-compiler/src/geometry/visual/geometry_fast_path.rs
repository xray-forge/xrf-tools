/// Whether a visual's faces also join its fast path, as an opaque surface's do (`fast_path_data`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GeometryFastPath {
  Joined,
  Left,
}
