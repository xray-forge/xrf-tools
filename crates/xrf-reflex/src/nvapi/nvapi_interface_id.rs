/// IDs by which `nvapi_QueryInterface` resolves NVAPI's functions, as listed in `nvapi_interface.h`.
pub(crate) struct NvapiInterfaceId;

impl NvapiInterfaceId {
  pub(crate) const INITIALIZE: u32 = 0x0150_e828;
  pub(crate) const UNLOAD: u32 = 0xd22b_dd7e;
  pub(crate) const D3D_SET_SLEEP_MODE: u32 = 0xac1c_a9e0;
  pub(crate) const D3D_SLEEP: u32 = 0x852c_d1d2;
  pub(crate) const D3D_SET_LATENCY_MARKER: u32 = 0xd998_4c05;
  pub(crate) const D3D_GET_LATENCY: u32 = 0x1a58_7f9c;
}
