import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { act, waitFor } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { ELevelsBulkRoute } from "@xrf/ipc/commands/levels-bulk";
import { mockIpcBulkRoutes, mockIpcCommands } from "@xrf/ipc/testing";

import { mockLevelViewContainer, renderLevelView, TLevelViewRenderResult } from "@/core/level/fixtures/level-container";
import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { clearLocalStorage } from "@/core/storage";
import { mockFlow } from "@/fixtures/utils/flow";
import { LevelViewerCaptureDialogHost } from "@/tools/level-viewer/components/capture/LevelViewerCaptureDialogHost";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";
import { LevelViewerRecordingService } from "@/tools/level-viewer/services/level-viewer-recording";
import { LevelViewerSnapshotService } from "@/tools/level-viewer/services/level-viewer-snapshot";

function renderDialog(): TLevelViewRenderResult & { service: LevelViewerCaptureService } {
  jest.spyOn(LevelViewerSnapshotService.prototype, "level", "get").mockReturnValue("levels/zaton");
  jest.spyOn(LevelViewerCaptureService.prototype, "level", "get").mockReturnValue(mockSelectedLevelDescription());

  const rendered: TLevelViewRenderResult = renderLevelView(
    <LevelViewerCaptureDialogHost />,
    mockLevelViewContainer([
      LevelViewerCaptureService,
      LevelViewerCaptureResultService,
      LevelViewerRecordingService,
      LevelViewerSnapshotService,
    ])
  );

  mockFlow(rendered.weather, "cutTo");
  mockFlow(rendered.weather, "release");
  jest.spyOn(rendered.captures, "captureMap").mockResolvedValue({ outcome: "completed", width: 2048, height: 2048 });

  return { ...rendered, service: rendered.container.get(LevelViewerCaptureService) };
}

async function openPlanned(service: LevelViewerCaptureService): Promise<void> {
  act(() => service.open());
  await waitFor(() => expect(service.canCapture).toBe(true));
}

beforeEach(() => {
  clearLocalStorage();
  // Signature and header of a 2048 by 2048 PNG.
  mockIpcBulkRoutes({
    [ELevelsBulkRoute.READ_SCREENSHOT]: Uint8Array.from([
      137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 8, 0, 0, 0, 8, 0,
    ]).buffer,
  });
  mockIpcCommands({
    [ELevelsCommand.FIND_SCREENSHOT_PATH]: "appdata/screenshots/map_zaton.png",
    [ELevelsCommand.PLAN_MAP]: {
      plan: { width: 2048, height: 1366, metresPerPixel: 0.5859375, tiles: 1, supersampling: 2 },
      supersampling: 2,
      supersamplings: [1, 2],
    },
  });
  URL.createObjectURL = jest.fn(() => "blob:map");
  URL.revokeObjectURL = jest.fn();
});

afterEach(() => {
  jest.restoreAllMocks();
});

describe("LevelViewerCaptureDialog", () => {
  it("shows the planned size, and offers only the supersampling it can be drawn at", async () => {
    const { service, getByText, getByRole } = renderDialog();

    await openPlanned(service);

    expect(getByText(/2,048 × 1,366 pixels · 0\.59 m a pixel · 1 tile/)).toBeInTheDocument();
    expect(getByRole("button", { name: "2×", pressed: true })).toBeEnabled();
    expect(getByRole("button", { name: "4×" })).toBeDisabled();
  });

  it("keeps the supersampling of the size while the parameters describe no map", async () => {
    const { service, getByText, getByRole } = renderDialog();

    await openPlanned(service);
    mockIpcCommands({ [ELevelsCommand.PLAN_MAP]: { plan: null, supersampling: 2, supersamplings: [1, 2] } });
    act(() => service.setMapParameters({ top: -1000 }));

    await waitFor(() => expect(getByText("—")).toBeInTheDocument());
    expect(getByRole("button", { name: "2×", pressed: true })).toBeEnabled();
    expect(getByRole("button", { name: "4×" })).toBeDisabled();
  });

  it("asks before deleting a capture again once closed while asking", async () => {
    const { service, getByRole, findByRole, queryByRole } = renderDialog();

    await openPlanned(service);
    await act(() => service.capture());
    await userEvent.click(await findByRole("button", { name: "Delete" }));

    expect(getByRole("button", { name: "Delete for good" })).toBeInTheDocument();

    await userEvent.click(getByRole("button", { name: "Close the capture" }));
    await waitFor(() => expect(queryByRole("dialog")).not.toBeInTheDocument());

    await openPlanned(service);
    await act(() => service.capture());

    expect(await findByRole("button", { name: "Delete" })).toBeInTheDocument();
    expect(queryByRole("button", { name: "Delete for good" })).not.toBeInTheDocument();
  });
});
