/// What a picked impostor stands for: its sector and its shader table entry.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticImpostorPick {
  pub sector: u32,
  pub shader_id: u16,
}
