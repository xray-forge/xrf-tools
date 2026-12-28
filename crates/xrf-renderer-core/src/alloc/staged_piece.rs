/// Consecutive elements of a lane in one staging buffer: `count` of them from element `first`, at byte `offset`.
#[derive(Clone, Debug)]
pub struct StagedPiece {
  pub buffer: wgpu::Buffer,
  pub offset: u64,
  pub first: u32,
  pub count: u32,
}
