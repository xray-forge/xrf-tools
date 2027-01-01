/// Result of picking an impostor: its sector and shader table entry.
#[derive(Clone, Copy, Debug)]
pub struct StaticImpostorPick {
  pub sector: u32,
  pub shader_id: u16,
}
