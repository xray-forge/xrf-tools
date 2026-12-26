#![expect(
  unsafe_code,
  reason = "loads NVIDIA's driver library and calls the functions it resolves"
)]

use std::ffi::c_void;

use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{s, w};

use crate::nvapi::nv_latency_marker_params::NvLatencyMarkerParams;
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;
use crate::nvapi::nv_set_sleep_mode_params::NvSetSleepModeParams;
use crate::nvapi::nvapi_interface_id::NvapiInterfaceId;

type QueryInterface = unsafe extern "C" fn(id: u32) -> *mut c_void;
type Initialize = unsafe extern "C" fn() -> i32;
type Unload = unsafe extern "C" fn() -> i32;
type SetSleepMode = unsafe extern "C" fn(device: *mut c_void, params: *mut NvSetSleepModeParams) -> i32;
type Sleep = unsafe extern "C" fn(device: *mut c_void) -> i32;
type SetLatencyMarker = unsafe extern "C" fn(device: *mut c_void, params: *mut NvLatencyMarkerParams) -> i32;
type GetLatency = unsafe extern "C" fn(device: *mut c_void, params: *mut NvLatencyResultParams) -> i32;

/// NVAPI from NVIDIA's driver (`nvapi64.dll`), initialized, with its Reflex functions resolved; dropping it unloads
/// NVAPI.
///
/// Nothing of NVAPI is linked, so a machine without NVIDIA's driver only fails to load it.
pub(crate) struct NvapiLibrary {
  module: HMODULE,
  unload: Unload,
  pub set_sleep_mode: SetSleepMode,
  pub sleep: Sleep,
  pub set_latency_marker: SetLatencyMarker,
  pub get_latency: GetLatency,
}

// SAFETY: the module handle and the functions it resolved are the process's, valid on any thread; the value is moved to
// the render thread and used there alone, never shared.
unsafe impl Send for NvapiLibrary {}

impl NvapiLibrary {
  /// `NVAPI_OK`.
  pub(crate) const OK: i32 = 0;

  /// Loads and initializes NVAPI and resolves the Reflex functions.
  ///
  /// # Errors
  ///
  /// Returns the reason when there is no NVIDIA driver, the driver lacks a function, or NVAPI does not initialize.
  pub(crate) fn load() -> Result<Self, String> {
    // SAFETY: loads the driver's library from the system directory alone, where the driver installs it, so a file of
    // that name beside the executable or in the working directory is never the one loaded.
    let module: HMODULE = unsafe { LoadLibraryExW(w!("nvapi64.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
      .map_err(|_| String::from("NVIDIA's driver library nvapi64.dll is not installed"))?;
    // SAFETY: the export NVIDIA's driver library resolves its functions through, read from the module just loaded.
    let Some(query) = (unsafe { GetProcAddress(module, s!("nvapi_QueryInterface")) }) else {
      Self::free(module);

      return Err(String::from("nvapi64.dll has no nvapi_QueryInterface"));
    };
    // SAFETY: `nvapi_QueryInterface` has this signature in every NVAPI.
    let query: QueryInterface = unsafe { std::mem::transmute::<_, QueryInterface>(query) };
    let started: Result<Self, String> = Self::start(module, query);

    if started.is_err() {
      Self::free(module);
    }

    started
  }

  /// Resolves the functions through `query` and initializes NVAPI; on failure the caller frees `module`.
  fn start(module: HMODULE, query: QueryInterface) -> Result<Self, String> {
    let initialize: *mut c_void = Self::resolve(query, NvapiInterfaceId::INITIALIZE, "NvAPI_Initialize")?;
    let unload: *mut c_void = Self::resolve(query, NvapiInterfaceId::UNLOAD, "NvAPI_Unload")?;
    let set_sleep_mode: *mut c_void =
      Self::resolve(query, NvapiInterfaceId::D3D_SET_SLEEP_MODE, "NvAPI_D3D_SetSleepMode")?;
    let sleep: *mut c_void = Self::resolve(query, NvapiInterfaceId::D3D_SLEEP, "NvAPI_D3D_Sleep")?;
    let set_latency_marker: *mut c_void = Self::resolve(
      query,
      NvapiInterfaceId::D3D_SET_LATENCY_MARKER,
      "NvAPI_D3D_SetLatencyMarker",
    )?;
    let get_latency: *mut c_void = Self::resolve(query, NvapiInterfaceId::D3D_GET_LATENCY, "NvAPI_D3D_GetLatency")?;
    // SAFETY: the pointer is `NvAPI_Initialize`, which takes nothing and must come before any other call.
    let status: i32 = unsafe { std::mem::transmute::<*mut c_void, Initialize>(initialize)() };

    if status != Self::OK {
      return Err(format!("NvAPI_Initialize failed with status {status}"));
    }

    // SAFETY: each pointer is the function its interface id names, of the signature `nvapi.h` declares for it.
    Ok(unsafe {
      Self {
        module,
        unload: std::mem::transmute::<*mut c_void, Unload>(unload),
        set_sleep_mode: std::mem::transmute::<*mut c_void, SetSleepMode>(set_sleep_mode),
        sleep: std::mem::transmute::<*mut c_void, Sleep>(sleep),
        set_latency_marker: std::mem::transmute::<*mut c_void, SetLatencyMarker>(set_latency_marker),
        get_latency: std::mem::transmute::<*mut c_void, GetLatency>(get_latency),
      }
    })
  }

  /// Returns the function with interface ID `id`, or an error naming `name` when the driver has none.
  fn resolve(query: QueryInterface, id: u32, name: &str) -> Result<*mut c_void, String> {
    // SAFETY: resolving an id answers its function or null, nothing else.
    let function: *mut c_void = unsafe { query(id) };

    if function.is_null() {
      Err(format!("the driver's NVAPI has no {name}"))
    } else {
      Ok(function)
    }
  }

  /// Frees the library without unloading NVAPI, which did not initialize.
  fn free(module: HMODULE) {
    // SAFETY: the module was loaded above and nothing of it is called after.
    let _ = unsafe { FreeLibrary(module) };
  }
}

impl Drop for NvapiLibrary {
  fn drop(&mut self) {
    // SAFETY: NVAPI started as this value was made; unloading pairs with that start, and nothing is called after.
    let _ = unsafe { (self.unload)() };
    Self::free(self.module);
  }
}
