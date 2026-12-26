import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { RenderResult } from "@testing-library/react";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { Nullable } from "@xrf/types";

import { mockArchiveFileDescriptor } from "@/core/archive/fixtures/archive.mocks";
import { TArchiveBytes } from "@/core/archive/lib/selection";
import { renderWithProviders } from "@/fixtures/utils/render";
import { ArchiveTexturePreview } from "@/tools/archives-explorer/components/explorer/preview/ArchiveTexturePreview";
import {
  IArchivesExplorerMock,
  mockArchivesExplorer,
  mockShownArchiveFile,
} from "@/tools/archives-explorer/fixtures/archives-explorer.mocks";

const BYTES: TArchiveBytes = new Uint8Array([0x89, 0x50, 0x4e, 0x47]);

const MIPPED: AssetTextureDescriptor = {
  size: 2048,
  shape: { width: 256, height: 128, mipmapLevels: 9, format: "DXT5" },
};

function renderPreview(descriptor: Nullable<AssetTextureDescriptor>): RenderResult {
  const explorer: IArchivesExplorerMock = mockArchivesExplorer();

  mockShownArchiveFile(
    explorer,
    mockArchiveFileDescriptor(),
    descriptor ? { kind: "texture" as const, descriptor, bytes: BYTES } : null
  );

  return renderWithProviders(<ArchiveTexturePreview />, { container: explorer.container });
}

describe("ArchiveTexturePreview", () => {
  beforeEach(() => {
    jest.spyOn(URL, "createObjectURL").mockImplementation(() => "blob:texture");
    jest.spyOn(URL, "revokeObjectURL").mockImplementation(() => undefined);
  });

  it("captions the source format and mip chain, not just the size", () => {
    const { getByText } = renderPreview(MIPPED);

    // The format and mip count come from the DDS header; the PNG has neither.
    expect(getByText("256 x 128 · DXT5 · 9 mips")).toBeTruthy();
  });

  it("names a missing mip chain rather than counting it as one", () => {
    // A texture without mips needs a linear filter, or WebGL renders it black, so the caption must point it out.
    const { getByText } = renderPreview({ size: 512, shape: { ...MIPPED.shape!, mipmapLevels: 1 } });

    expect(getByText(/no mips$/)).toBeTruthy();
  });

  it("paints the decoded bytes it was handed", () => {
    const { container } = renderPreview(MIPPED);

    expect(container.querySelector("img")?.getAttribute("src")).toBe("blob:texture");
  });

  it("shows nothing to preview when the header would not parse", () => {
    // The read succeeds without a shape, so this state arrives as content, not as an error.
    const { getByText } = renderPreview({ size: 2048, shape: null });

    expect(getByText("Preview unavailable")).toBeTruthy();
  });

  it("shows nothing to preview when the texture was not read", () => {
    const { getByText } = renderPreview(null);

    expect(getByText("Preview unavailable")).toBeTruthy();
  });
});
