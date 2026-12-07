// What NVAPI's own headers declare of the structs, version words and interface ids the Reflex bindings use, for the
// crate's tests to compare the bindings with.
#include <stddef.h>
#include <string.h>

#include "nvapi.h"
#include "nvapi_interface.h"

const NvU32 xrf_nvapi_set_sleep_mode_size = sizeof(NV_SET_SLEEP_MODE_PARAMS_V1);
const NvU32 xrf_nvapi_set_sleep_mode_version = NV_SET_SLEEP_MODE_PARAMS_VER1;
const NvU32 xrf_nvapi_set_sleep_mode_offsets[] = {
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, version),
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, bLowLatencyMode),
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, bLowLatencyBoost),
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, minimumIntervalUs),
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, bUseMarkersToOptimize),
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, bUseMinQueueTime),
  offsetof(NV_SET_SLEEP_MODE_PARAMS_V1, rsvd),
};

const NvU32 xrf_nvapi_latency_marker_size = sizeof(NV_LATENCY_MARKER_PARAMS_V1);
const NvU32 xrf_nvapi_latency_marker_version = NV_LATENCY_MARKER_PARAMS_VER1;
const NvU32 xrf_nvapi_latency_marker_offsets[] = {
  offsetof(NV_LATENCY_MARKER_PARAMS_V1, version),
  offsetof(NV_LATENCY_MARKER_PARAMS_V1, frameID),
  offsetof(NV_LATENCY_MARKER_PARAMS_V1, markerType),
  offsetof(NV_LATENCY_MARKER_PARAMS_V1, rsvd0),
  offsetof(NV_LATENCY_MARKER_PARAMS_V1, rsvd),
};
const NvU32 xrf_nvapi_latency_marker_types[] = {
  SIMULATION_START, SIMULATION_END, RENDERSUBMIT_START, RENDERSUBMIT_END, PRESENT_START, PRESENT_END, INPUT_SAMPLE,
};

const NvU32 xrf_nvapi_latency_result_size = sizeof(NV_LATENCY_RESULT_PARAMS_V1);
const NvU32 xrf_nvapi_latency_result_version = NV_LATENCY_RESULT_PARAMS_VER1;
const NvU32 xrf_nvapi_latency_result_offsets[] = {
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, version),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, rsvd),
};

const NvU32 xrf_nvapi_frame_report_size = sizeof(((NV_LATENCY_RESULT_PARAMS_V1 *)0)->frameReport[0]);
const NvU32 xrf_nvapi_frame_report_offsets[] = {
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].frameID) - offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].inputSampleTime) -
    offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].simStartTime) -
    offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].gpuRenderEndTime) -
    offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].gpuActiveRenderTimeUs) -
    offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].cameraConstructedTime) -
    offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
  offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport[0].rsvd) - offsetof(NV_LATENCY_RESULT_PARAMS_V1, frameReport),
};

const NvU32 xrf_nvapi_ok = NVAPI_OK;

// The id the interface table gives `name`, or zero where it lists no such function.
NvU32 xrf_nvapi_interface_id(const char *name) {
  for (size_t index = 0; index < sizeof(nvapi_interface_table) / sizeof(nvapi_interface_table[0]); index++) {
    if (strcmp(nvapi_interface_table[index].func, name) == 0) {
      return nvapi_interface_table[index].id;
    }
  }

  return 0;
}
