/// Origin of a slot, kept on the CPU to resolve a pick.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSlotInfo {
  pub sector: u32,
  pub shader_id: u16,
  /// Index in the pack of the sector's instanced mesh, or `None` for baked geometry.
  pub mesh: Option<u32>,
  /// First place of the mesh, from which a picked place's instance is counted.
  pub first_place: u32,
}

impl StaticSlotInfo {
  /// Sector value of a spawned model's slot.
  pub(crate) const NO_SECTOR: u32 = u32::MAX;
}
