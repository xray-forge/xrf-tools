import { afterEach, beforeAll, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { act, fireEvent, RenderResult } from "@testing-library/react";
import { AsyncState } from "@xrf/async";
import { EAssetsBulkRoute } from "@xrf/ipc/commands/assets-bulk";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import { IpcBulkRouteFetch, mockIpcBulkRoutes } from "@xrf/ipc/testing";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { mockTextureDescription } from "@/core/textures/fixtures/texture.mocks";
import {
  DEFAULT_TEXTURE_PREVIEW_OPTIONS,
  ETexturePreviewMode,
  ITexturePreviewComparison,
} from "@/core/textures/lib/texture-preview";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureViewService } from "@/core/textures/services/texture-view";
import { mockInjectedService } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";

let TexturePreview: typeof import("./TexturePreview").TexturePreview;

beforeAll(async () => {
  // Only the preview's choice of surface is under test; its WebGL scene cannot run in jsdom.
  jest.doMock("@/core/textures/components/preview/TextureSurface", () => ({
    TextureSurface: () => <div data-testid={"texture-surface"} />,
  }));

  ({ TexturePreview } = await import("./TexturePreview"));
});

const SHAPED: TextureDescription = mockTextureDescription("ston\\ston_beton05", {
  base: { size: 2048, shape: { width: 256, height: 128, mipmapLevels: 9, format: "DXT5" } },
});

function renderPreview(
  selected: Nullable<TextureDescription>,
  isReading: boolean = false,
  comparison: Nullable<ITexturePreviewComparison> = null
): RenderResult {
  const { service, container } = mockInjectedService(TextureSelectionService, [AssetService, TextureViewService]);

  service.selected = isReading ? AsyncState.loading(selected) : AsyncState.ready(selected);
  service.preview = AsyncState.ready(selected ? new ArrayBuffer(4) : null);

  return renderWithProviders(<TexturePreview comparison={comparison} />, { container });
}

describe("TexturePreview", () => {
  beforeEach(() => {
    jest.spyOn(URL, "createObjectURL").mockImplementation(() => "blob:texture");
    jest.spyOn(URL, "revokeObjectURL").mockImplementation(() => undefined);
  });

  afterEach(() => {
    jest.restoreAllMocks();
  });

  it("captions what the texture is once it has been read", () => {
    const { getByText } = renderPreview(SHAPED);

    expect(getByText("256 x 128 · DXT5 · 9 mips")).toBeTruthy();
  });

  it("keeps its frame while the next texture is read", () => {
    const { getByTestId, getByText, queryByText } = renderPreview(SHAPED, true);

    expect(getByTestId("texture-preview")).toBeTruthy();
    expect(getByText("Reading…")).toBeTruthy();
    expect(queryByText("256 x 128 · DXT5 · 9 mips")).toBeNull();
    expect(getByTestId("texture-preview-body")).toHaveClass("bg-viewport-backdrop");
    expect(getByTestId("texture-preview-body")).not.toHaveClass("checkerboard");
  });

  it("says nothing is open when nothing is", () => {
    const { getByText } = renderPreview(null);

    expect(getByText("No texture open")).toBeTruthy();
  });

  it("shows surface mode while the independent PNG preview is still loading", () => {
    const { service, container } = mockInjectedService(TextureSelectionService, [TextureViewService]);

    service.selected = AsyncState.ready(SHAPED);
    service.preview = AsyncState.loading();

    container
      .get(TextureViewService)
      .setOptions({ ...DEFAULT_TEXTURE_PREVIEW_OPTIONS, mode: ETexturePreviewMode.SURFACE });

    const { getByTestId, queryByText } = renderWithProviders(<TexturePreview />, { container });

    expect(getByTestId("texture-surface")).toBeTruthy();
    expect(getByTestId("texture-preview-body")).toHaveClass("checkerboard");
    expect(queryByText("Reading…")).toBeNull();
  });

  it("keeps image mode waiting for its PNG preview", () => {
    const { service, container } = mockInjectedService(TextureSelectionService, [TextureViewService]);

    service.selected = AsyncState.ready(SHAPED);
    service.preview = AsyncState.loading();

    const { getByText, getByTestId, queryByTestId } = renderWithProviders(<TexturePreview />, { container });

    expect(getByText("Reading…")).toBeTruthy();
    expect(queryByTestId("texture-surface")).toBeNull();
    expect(getByTestId("texture-preview-body")).toHaveClass("bg-viewport-backdrop");
    expect(getByTestId("texture-preview-body")).not.toHaveClass("checkerboard");
  });

  it("keeps surface mode waiting while the next description is loading", () => {
    const { service, container } = mockInjectedService(TextureSelectionService, [TextureViewService]);

    service.selected = AsyncState.loading(SHAPED);
    service.preview = AsyncState.ready(new ArrayBuffer(4));

    container
      .get(TextureViewService)
      .setOptions({ ...DEFAULT_TEXTURE_PREVIEW_OPTIONS, mode: ETexturePreviewMode.SURFACE });

    const { getByText, queryByTestId } = renderWithProviders(<TexturePreview />, { container });

    expect(getByText("Reading…")).toBeTruthy();
    expect(queryByTestId("texture-surface")).toBeNull();
  });

  it("shows the actual PNG read error in the gray preview frame", () => {
    const { service, container } = mockInjectedService(TextureSelectionService, [TextureViewService]);

    service.selected = AsyncState.ready(SHAPED);
    service.preview = AsyncState.failed(new Error("Archive is temporarily unavailable"));

    const { getByRole, getByTestId, queryByText } = renderWithProviders(<TexturePreview />, { container });

    expect(getByRole("alert")).toHaveTextContent("Archive is temporarily unavailable");
    expect(getByTestId("texture-preview-body")).toHaveClass("bg-viewport-backdrop");
    expect(queryByText("Preview unavailable")).toBeNull();
  });

  it("retries the original request after a PNG failure and displays the recovered image", async () => {
    const { service, container } = mockInjectedService(TextureSelectionService, [AssetService, TextureViewService]);
    const describeTexture = jest.spyOn(texturesCommands, "describe").mockResolvedValue(SHAPED);
    const readTexture = jest
      .fn<IpcBulkRouteFetch<EAssetsBulkRoute.READ_TEXTURE>>()
      .mockRejectedValueOnce(new Error("Archive is temporarily unavailable"))
      .mockResolvedValue(new ArrayBuffer(4));

    mockIpcBulkRoutes({ [EAssetsBulkRoute.READ_TEXTURE]: readTexture });

    await service.open(SHAPED.source, SHAPED.roots);

    const { getByRole, queryByRole } = renderWithProviders(<TexturePreview />, { container });

    await act(async () => {
      fireEvent.click(getByRole("button", { name: "Retry" }));
    });

    expect(describeTexture.mock.calls).toEqual([
      [SHAPED.source, SHAPED.roots],
      [SHAPED.source, SHAPED.roots],
    ]);
    expect(readTexture).toHaveBeenCalledTimes(2);
    expect(getByRole("img", { name: SHAPED.reference })).toBeTruthy();
    expect(queryByRole("alert")).toBeNull();
  });

  it("keeps surface mode available after the PNG preview fails", () => {
    const { service, container } = mockInjectedService(TextureSelectionService, [TextureViewService]);

    service.selected = AsyncState.ready(SHAPED);
    service.preview = AsyncState.failed(new Error("Archive is temporarily unavailable"));

    container
      .get(TextureViewService)
      .setOptions({ ...DEFAULT_TEXTURE_PREVIEW_OPTIONS, mode: ETexturePreviewMode.SURFACE });

    const { getByTestId, queryByRole } = renderWithProviders(<TexturePreview />, { container });

    expect(getByTestId("texture-surface")).toBeTruthy();
    expect(queryByRole("alert")).toBeNull();
  });

  it("shows one picture when there is nothing to compare it with", () => {
    const { queryByTestId, getByTestId } = renderPreview(SHAPED);

    expect(getByTestId("texture-preview")).toBeTruthy();
    expect(queryByTestId("texture-image-pane-comparison")).toBeNull();
  });

  it("pairs the file with the encoding that would replace it", () => {
    // Side by side rather than one over the other: what a re-encode costs shows up as a difference between two
    // pictures of the same texels, and the captions have to say which is which.
    const { getByTestId, getByText } = renderPreview(SHAPED, false, {
      label: "BC7",
      preview: AsyncState.ready(new ArrayBuffer(4)),
    });

    expect(getByTestId("texture-image-pane-current")).toBeTruthy();
    expect(getByTestId("texture-image-pane-comparison")).toBeTruthy();
    expect(getByText("On disk — 256 x 128 · DXT5 · 9 mips")).toBeTruthy();
    expect(getByText("Would write — BC7")).toBeTruthy();
  });

  it("holds the pair open while the second picture is still being read", () => {
    // The pane is captioned before it has anything to draw, so choosing a format does not make the picture beside it
    // jump away and come back.
    const { getByTestId, getByText } = renderPreview(SHAPED, false, {
      label: "BC7",
      preview: AsyncState.loading(),
    });

    expect(getByTestId("texture-image-pane-current")).toBeTruthy();
    expect(getByText("Would write — BC7")).toBeTruthy();
  });
});
