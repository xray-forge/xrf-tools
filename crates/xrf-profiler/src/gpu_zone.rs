/// Named stretch of GPU work between the timestamps the GPU wrote at its start and end.
pub struct GpuZone<N> {
  pub name: N,
  pub begin: u64,
  pub end: u64,
}
