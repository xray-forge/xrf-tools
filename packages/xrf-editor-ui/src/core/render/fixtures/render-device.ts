import { act } from "@testing-library/react";
import { runInAction } from "@wirestate/mobx";
import { RenderDeviceReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { mockRenderDeviceReport } from "@/core/render/fixtures/render.mocks";
import { RenderDeviceService } from "@/core/render/services/render-device";

/**
 * Stands in for the GPU the renderer names as it starts, or for none as it lets the GPU go.
 *
 * @param device - The service hearing the renderer.
 * @param report - The GPU and what it can do, the rest as `mockRenderDeviceReport` has it; null for none.
 */
export function noteRenderDevice(device: RenderDeviceService, report: Nullable<Partial<RenderDeviceReport>>): void {
  act(() => {
    runInAction(() => {
      device.device = report ? mockRenderDeviceReport(report) : null;
    });
  });
}
