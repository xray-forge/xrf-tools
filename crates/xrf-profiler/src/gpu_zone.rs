/// One stretch of GPU work, named, between the timestamps the GPU wrote as it began and ended.
pub struct GpuZone<N> {
  pub name: N,
  pub begin: u64,
  pub end: u64,
}
