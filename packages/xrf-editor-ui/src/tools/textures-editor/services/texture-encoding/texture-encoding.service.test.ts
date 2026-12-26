import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { ETexturesBulkRoute } from "@xrf/ipc/commands/textures-bulk";
import { listMockBulkCalls, listMockInvokeCalls, mockIpcBulkRoutes, resetMockInvoke } from "@xrf/ipc/testing";
import {
  TextureDescription,
  TextureEncodingComparison,
  TextureEncodingReport,
  TexturesCompareRequest,
} from "@xrf/ipc/types/xrf-editor-textures";

import {
  MOCK_TEXTURE_DOCUMENT_ID,
  mockTextureDescription,
  mockTextureEncodingComparison,
} from "@/core/textures/fixtures/texture.mocks";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { deferred, IDeferred } from "@/fixtures/utils/promise";
import {
  IMockTextureFiles,
  MOCK_TEXTURE_STAMP,
  mockTextureEditorCommands,
  mockTexturesEditor,
} from "@/tools/textures-editor/fixtures/editor.mocks";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

import { TextureEncodingService } from "./texture-encoding.service";

async function mockEncoding(): Promise<{
  container: Container;
  document: TextureDocumentService;
  files: IMockTextureFiles;
  service: TextureEncodingService;
}> {
  const { container, files } = await mockTexturesEditor();
  const document: TextureDocumentService = container.get(TextureDocumentService);
  const service: TextureEncodingService = container.get(TextureEncodingService);

  container.provision();

  await waitFor(() => expect(document.held.isReady).toBe(true));

  return { container, document, files, service };
}

describe("TextureEncodingService", () => {
  beforeEach(() => resetMockInvoke());

  it("applies its mobx annotations", async () => {
    // Missing observable annotations would pass every other test here and break only in the running app.
    const { service } = await mockEncoding();

    expect(isComputedProp(service, "chosen")).toBe(true);
    expect(isComputedProp(service, "chosenReport")).toBe(true);
    expect(isComputedProp(service, "comparison")).toBe(true);
  });

  it("weighs nothing until it is asked", async () => {
    // Encoding BC7 alone takes over a second on a large texture, so a comparison runs only on request.
    const { service } = await mockEncoding();

    expect(service.comparison).toBeNull();
    expect(listMockInvokeCalls(ETexturesCommand.COMPARE_ENCODINGS)).toHaveLength(0);
  });

  it("weighs the reading the texture is made of, in its document", async () => {
    const { service } = await mockEncoding();

    await service.run("kaiser");

    const request: TexturesCompareRequest = (
      listMockInvokeCalls(ETexturesCommand.COMPARE_ENCODINGS)[0] as { request: TexturesCompareRequest }
    ).request;

    expect(request).toMatchObject({ documentId: MOCK_TEXTURE_DOCUMENT_ID, read: MOCK_TEXTURE_STAMP });
    expect(service.comparison?.candidates).toHaveLength(2);
  });

  it("shows no comparison of another texture's document", async () => {
    // A comparison describes the pixels of one file only.
    const { container, document, service } = await mockEncoding();
    const other: TextureDescription = mockTextureDescription("ston\\ston_beton06");

    await service.run("kaiser");

    mockTextureEditorCommands(other, {
      [ETexturesCommand.OPEN_DOCUMENT]: { sessionId: "5ffb9fb7-b48b-4b55-b713-d7941d623cbe" },
    });

    await container.get(TextureSelectionService).open(other.source, other.roots);
    await waitFor(() => expect(document.held.value).toBe("5ffb9fb7-b48b-4b55-b713-d7941d623cbe"));

    expect(service.comparison).toBeNull();
  });

  it("makes a choice a step that says what the file is to hold, undone back to the file as read", async () => {
    const { document, service } = await mockEncoding();

    await service.run("kaiser");
    service.choose("bc3");

    expect(document.content).toEqual({ format: "bc3", read: MOCK_TEXTURE_STAMP });
    expect(service.chosenReport?.label).toBe("BC3 (DXT5)");
    expect(document.document.history.undoLabel).toBe("Encode as BC3 (DXT5)");

    service.choose("bc1");

    expect(document.document.history.undoLabel).toBe("Encode as BC1 (DXT1)");

    document.document.history.undo();

    expect(service.chosen).toBe("bc3");

    document.document.history.undo();

    expect(service.chosen).toBeNull();
    expect(document.document.unsavedCount).toBe(0);
  });

  it("does not choose an encode the document did not keep", async () => {
    const comparison: TextureEncodingComparison = mockTextureEncodingComparison({ read: MOCK_TEXTURE_STAMP });
    const { container } = await mockTexturesEditor(undefined, {
      [ETexturesCommand.COMPARE_ENCODINGS]: (): TextureEncodingComparison => ({
        ...comparison,
        candidates: comparison.candidates.map((candidate: TextureEncodingReport) => ({
          ...candidate,
          isKept: candidate.format !== "bc3",
        })),
      }),
    });
    const document: TextureDocumentService = container.get(TextureDocumentService);
    const service: TextureEncodingService = container.get(TextureEncodingService);

    container.provision();

    await waitFor(() => expect(document.held.isReady).toBe(true));
    await service.run("kaiser");
    service.choose("bc3");

    expect(service.chosen).toBeNull();
    expect(document.document.history.undoLabel).toBeNull();

    service.choose("bc1");

    expect(service.chosen).toBe("bc1");
  });

  it("lets go of the chosen format as a step of its own", async () => {
    const { document, service } = await mockEncoding();

    await service.run("kaiser");
    service.choose("bc3");
    service.choose("bc3");

    expect(service.chosen).toBeNull();
    expect(document.document.history.undoLabel).toBe("Keep the texture as read");
    expect(document.document.unsavedCount).toBe(0);
  });

  it("keeps the choice when the same pixels are weighed again", async () => {
    // The choice names a reading and a format, not the comparison that showed it.
    const { service } = await mockEncoding();

    await service.run("kaiser");
    service.choose("bc1");
    await service.run("kaiser");

    expect(service.chosen).toBe("bc1");
  });

  it("draws what the texture is to hold, and lets the picture go once that is the file again", async () => {
    // The picture is read when a format is chosen, not for every compared candidate.
    const { document, service } = await mockEncoding();

    await service.run(null);

    expect(service.preview.isIdle).toBe(true);

    service.choose("bc3");

    await waitFor(() => expect(service.preview.value).toEqual(new ArrayBuffer(8)));
    expect(listMockBulkCalls(ETexturesBulkRoute.READ_CONTENT).at(-1)).toEqual({
      content: { format: "bc3", read: MOCK_TEXTURE_STAMP },
      documentId: MOCK_TEXTURE_DOCUMENT_ID,
    });

    document.document.history.undo();

    await waitFor(() => expect(service.preview.isIdle).toBe(true));
  });

  it("keeps the choice when its picture cannot be decoded", async () => {
    const { service } = await mockEncoding();

    await service.run(null);

    mockIpcBulkRoutes({
      [ETexturesBulkRoute.READ_CONTENT]: () => {
        throw new Error("The formats weighed do not carry that one");
      },
    });

    service.choose("bc3");

    // The choice stays, since the encode can be saved even when its picture fails.
    await waitFor(() => expect(service.preview.error?.message).toContain("do not carry that one"));
    expect(service.chosen).toBe("bc3");
  });

  it("does not publish the picture of a choice undone while it was read", async () => {
    const { document, service } = await mockEncoding();
    const pending: IDeferred<ArrayBuffer> = deferred();

    await service.run(null);

    mockIpcBulkRoutes({ [ETexturesBulkRoute.READ_CONTENT]: () => pending.promise });

    service.choose("bc3");
    document.document.history.undo();
    pending.resolve(new ArrayBuffer(8));

    await waitFor(() => expect(service.preview.isIdle).toBe(true));
    expect(service.preview.value).toBeNull();
  });
});
