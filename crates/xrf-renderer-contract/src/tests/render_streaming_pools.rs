use crate::RenderStreamingPools;

const MEBIBYTE: u64 = 1024 * 1024;
const GIBIBYTE: u64 = 1024 * MEBIBYTE;

// The defaults are sized for a 6 GB card or an 8 GB unified machine: there the driver's budget decides, and the floor
// holds where it tells nothing.
#[test]
fn sizes_each_pool_from_the_drivers_budget_between_its_floor_and_most() {
  let pools: RenderStreamingPools = RenderStreamingPools::default();

  assert_eq!(
    pools.get_texture_bytes(Some(6 * GIBIBYTE)),
    3 * GIBIBYTE,
    "half the budget"
  );
  assert_eq!(
    pools.get_geometry_bytes(Some(12 * GIBIBYTE)),
    GIBIBYTE,
    "a twelfth of it"
  );
  assert_eq!(
    pools.get_texture_bytes(None),
    2 * GIBIBYTE,
    "the floor where the driver tells nothing"
  );
  assert_eq!(
    pools.get_geometry_bytes(Some(GIBIBYTE)),
    512 * MEBIBYTE,
    "the floor under a small budget"
  );
  assert_eq!(pools.get_texture_bytes(Some(64 * GIBIBYTE)), 16 * GIBIBYTE, "the most");
}

#[test]
fn holds_a_pool_set_in_mebibytes_whatever_the_driver_budgets() {
  let pools: RenderStreamingPools = RenderStreamingPools {
    textures: Some(1024),
    geometry: Some(256),
  };

  assert_eq!(pools.get_texture_bytes(Some(64 * GIBIBYTE)), GIBIBYTE);
  assert_eq!(pools.get_geometry_bytes(None), 256 * MEBIBYTE);
}
