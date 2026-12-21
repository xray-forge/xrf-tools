import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { listMockInvokeCalls, resetMockInvoke } from "@xrf/ipc/testing";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";

import { MOCK_TEXTURE_DOCUMENT_ID, mockTextureDescription } from "@/core/textures/fixtures/texture.mocks";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import {
  IMockTextureFiles,
  MOCK_TEXTURE_STAMP,
  mockTextureEditorCommands,
  mockTexturesEditor,
  mockWritableTexture,
} from "@/tools/textures-editor/fixtures/editor.mocks";

import { TextureDocumentService } from "./texture-document.service";

async function mockDocument(description?: TextureDescription): Promise<{
  container: Container;
  files: IMockTextureFiles;
  service: TextureDocumentService;
  selection: TextureSelectionService;
}> {
  const { container, files } = await mockTexturesEditor(description);
  const service: TextureDocumentService = container.get(TextureDocumentService);

  container.provision();

  await waitFor(() => expect(service.held.isReady).toBe(true));

  return { container, files, selection: container.get(TextureSelectionService), service };
}

describe("TextureDocumentService", () => {
  beforeEach(() => resetMockInvoke());

  it("applies its mobx annotations", async () => {
    const { service } = await mockDocument();

    expect(isComputedProp(service, "form")).toBe(true);
    expect(isComputedProp(service, "content")).toBe(true);
  });

  it("opens a document of the texture on screen, its file as first read", async () => {
    const { service } = await mockDocument();

    expect(service.held.value).toBe(MOCK_TEXTURE_DOCUMENT_ID);
    expect(service.content).toEqual({ format: null, read: MOCK_TEXTURE_STAMP });
    expect(service.document.unsavedCount).toBe(0);
  });

  it("reads the size off the DDS header rather than the descriptor's own copy", async () => {
    const { service } = await mockDocument(
      mockWritableTexture({
        base: {
          shape: { format: "DXT5", height: 256, mipmapLevels: 1, width: 512 },
          size: 1,
        } as TextureDescription["base"],
      })
    );

    expect(service.form?.width).toBe(512);
    expect(service.form?.height).toBe(256);
  });

  it("makes each field's change a step named after it, undone to the field as read", async () => {
    const { service } = await mockDocument();
    const revealed: Array<ReadonlyArray<string>> = [];

    service.fields.onReveal((keys) => revealed.push(keys));
    service.document.edit("Change Bump texture", () => service.fields.change({ bumpName: "ston\\other_bump" }));
    service.document.history.seal();

    expect(service.form?.bumpName).toBe("ston\\other_bump");
    expect(service.document.history.undoLabel).toBe("Change Bump texture");

    service.document.history.undo();

    expect(service.form?.bumpName).toBe(mockWritableTexture().form.bumpName);
    expect(revealed).toEqual([["bumpName"]]);
  });

  it("keeps edits and what the texture holds when the same file is described again", async () => {
    const { selection, service } = await mockDocument();

    service.document.step("Encode as BC3 (DXT5)", () =>
      service.texture.change({ content: { format: "bc3", read: MOCK_TEXTURE_STAMP } })
    );

    await selection.retry();

    expect(service.content).toEqual({ format: "bc3", read: MOCK_TEXTURE_STAMP });
    expect(service.document.unsavedCount).toBe(1);
  });

  it("takes a texture changed on disk as a new reading, dropping what encoded the old one", async () => {
    // The steps were of pixels that are no longer the file's; an undo past this must not offer to write them back.
    const { files, selection, service } = await mockDocument();

    service.document.step("Encode as BC3 (DXT5)", () =>
      service.texture.change({ content: { format: "bc3", read: MOCK_TEXTURE_STAMP } })
    );

    files.stamp = { modifiedMs: 9, size: 4 };

    await selection.retry();

    expect(service.content).toEqual({ format: null, read: { modifiedMs: 9, size: 4 } });
    expect(service.document.history.undoLabel).toBeNull();
  });

  it("tells the backend which pixels a step can still bring back once one no longer can", async () => {
    const { service } = await mockDocument();
    const bc3 = { format: "bc3", read: MOCK_TEXTURE_STAMP } as const;
    const bc1 = { format: "bc1", read: MOCK_TEXTURE_STAMP } as const;
    const asRead = { format: null, read: MOCK_TEXTURE_STAMP };

    service.document.step("Encode as BC3 (DXT5)", () => service.texture.change({ content: bc3 }));

    await waitFor(() =>
      expect(listMockInvokeCalls(ETexturesCommand.RETAIN_CONTENTS).at(-1)).toEqual({
        documentId: MOCK_TEXTURE_DOCUMENT_ID,
        contents: [asRead, asRead, bc3, bc3],
      })
    );

    service.document.history.undo();
    service.document.step("Encode as BC1 (DXT1)", () => service.texture.change({ content: bc1 }));

    await waitFor(() =>
      expect(listMockInvokeCalls(ETexturesCommand.RETAIN_CONTENTS).at(-1)).toEqual({
        documentId: MOCK_TEXTURE_DOCUMENT_ID,
        contents: [asRead, asRead, bc1, bc1],
      })
    );
  });

  it("opens another document for another texture and closes the one before", async () => {
    const { selection, service } = await mockDocument();
    const other: TextureDescription = mockTextureDescription("ston\\ston_beton06");

    service.document.edit("Change Bump texture", () => service.fields.change({ bumpName: "ston\\other_bump" }));

    mockTextureEditorCommands(other);
    await selection.open(other.source, other.roots);
    await waitFor(() => expect(service.held.isReady).toBe(true));

    expect(listMockInvokeCalls(ETexturesCommand.OPEN_DOCUMENT)).toHaveLength(2);
    expect(service.document.source?.description.reference).toBe("ston\\ston_beton06");
    expect(service.document.unsavedCount).toBe(0);
    await waitFor(() => expect(listMockInvokeCalls(ETexturesCommand.CLOSE_DOCUMENT)).toHaveLength(1));
  });

  it("takes the same name under other roots for another texture", async () => {
    const { selection, service } = await mockDocument();
    const other: TextureDescription = mockWritableTexture({ roots: { asset: null, roots: [{ path: "D:/other" }] } });

    service.document.edit("Change Bump texture", () => service.fields.change({ bumpName: "ston\\other_bump" }));

    mockTextureEditorCommands(other);
    await selection.open(other.source, other.roots);

    expect(service.document.unsavedCount).toBe(0);
    expect(service.form?.bumpName).toBe(other.form.bumpName);
  });

  it("closes the document with the texture", async () => {
    const { selection, service } = await mockDocument();

    selection.clear();

    expect(service.document.source).toBeNull();
    expect(service.held.isIdle).toBe(true);
    await waitFor(() => expect(listMockInvokeCalls(ETexturesCommand.CLOSE_DOCUMENT)).toHaveLength(1));
  });
});
