import { act } from "@testing-library/react";
import { runInAction } from "@wirestate/mobx";
import { RenderDeviceReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { mockRenderDeviceReport } from "@/core/render/fixtures/render.mocks";
import { RenderDeviceService } from "@/core/render/services/render-device";

/**
 * Sets the GPU a device service reports.
 *
 * @param device - Service to update.
 * @param report - Overrides of `mockRenderDeviceReport`, or null for no GPU.
 */
export function noteRenderDevice(device: RenderDeviceService, report: Nullable<Partial<RenderDeviceReport>>): void {
  act(() => {
    runInAction(() => {
      device.device = report ? mockRenderDeviceReport(report) : null;
    });
  });
}
