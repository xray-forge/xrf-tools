import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { IpcCommandMocks, listMockInvokeCalls, resetMockInvoke } from "@xrf/ipc/testing";
import { FileStamp } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { MOCK_TEXTURE_DOCUMENT_ID } from "@/core/textures/fixtures/texture.mocks";
import {
  IMockTextureFiles,
  MOCK_TEXTURE_STAMP,
  mockTexturesEditor,
  mockWritableTexture,
} from "@/tools/textures-editor/fixtures/editor.mocks";
import { TextureDescriptorService } from "@/tools/textures-editor/services/texture-descriptor";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";
import { TextureEncodingService } from "@/tools/textures-editor/services/texture-encoding";

import { TextureSaveService } from "./texture-save.service";

async function mockSave(
  description: TextureDescription = mockWritableTexture(),
  responses: IpcCommandMocks = {}
): Promise<{
  container: Container;
  document: TextureDocumentService;
  encoding: TextureEncodingService;
  files: IMockTextureFiles;
  service: TextureSaveService;
}> {
  const { container, files } = await mockTexturesEditor(description, responses);
  const document: TextureDocumentService = container.get(TextureDocumentService);

  container.provision();

  await waitFor(() => expect(document.held.isReady).toBe(true));

  return {
    container,
    document,
    encoding: container.get(TextureEncodingService),
    files,
    service: container.get(TextureSaveService),
  };
}

describe("TextureSaveService", () => {
  beforeEach(() => resetMockInvoke());

  it("writes every field of the descriptor and leaves the texture alone where it is unchanged", async () => {
    const { container, document, files, service } = await mockSave();

    container.get(TextureDescriptorService).edit("Bump texture", { bumpName: "ston\\other_bump" });

    expect(await service.save()).toBe(true);
    expect(files.saves).toHaveLength(1);
    expect(files.saves[0].descriptor.form).toEqual(document.form);
    expect(files.saves[0].texture).toBeNull();
    expect(document.document.unsavedCount).toBe(0);
  });

  it("writes the descriptor and the texture as one save, which an undo then shows as unsaved", async () => {
    const { document, encoding, files, service } = await mockSave();

    await encoding.run(null);
    encoding.choose("bc3");

    expect(await service.save()).toBe(true);
    expect(files.saves[0].texture).toEqual({
      content: { format: "bc3", read: MOCK_TEXTURE_STAMP },
      documentId: MOCK_TEXTURE_DOCUMENT_ID,
      expected: MOCK_TEXTURE_STAMP,
    });

    // The file is the encode now, of the pixels the document kept from before it.
    expect(document.document.unsavedCount).toBe(0);
    expect(encoding.chosen).toBe("bc3");

    document.document.history.undo();

    expect(document.content).toEqual({ format: null, read: MOCK_TEXTURE_STAMP });
    expect(document.document.unsavedCount).toBe(1);
  });

  it("writes the pixels as read back past a save that encoded them, guarded by the file as that save left it", async () => {
    const { document, encoding, files, service } = await mockSave();

    await encoding.run(null);
    encoding.choose("bc3");
    await service.save();

    const encoded: FileStamp = files.stamp;

    document.document.history.undo();

    expect(await service.save()).toBe(true);
    expect(files.saves[1].texture).toEqual({
      content: { format: null, read: MOCK_TEXTURE_STAMP },
      documentId: MOCK_TEXTURE_DOCUMENT_ID,
      expected: encoded,
    });
    expect(document.document.unsavedCount).toBe(0);

    // And forward again, to the same encode of the same pixels.
    document.document.history.redo();

    expect(await service.save()).toBe(true);
    expect(files.saves[2].texture?.content).toEqual({ format: "bc3", read: MOCK_TEXTURE_STAMP });
  });

  it("keeps every edit and reads nothing again after a stopped save, which wrote nothing", async () => {
    const { document, encoding, service } = await mockSave(mockWritableTexture(), {
      [ETexturesCommand.SAVE]: { outcome: EJobOutcome.CANCELLED, written: [] },
    });

    await encoding.run(null);
    encoding.choose("bc3");

    expect(await service.save()).toBe(false);
    expect(encoding.chosen).toBe("bc3");
    expect(document.document.unsavedCount).toBe(1);
    expect(listMockInvokeCalls(ETexturesCommand.DESCRIBE)).toHaveLength(1);
  });

  it("offers no save for a texture served out of an archive", async () => {
    // There is no file to replace, so a save would be a promise the editor cannot keep.
    const { container, files, service } = await mockSave(mockWritableTexture({ targets: null }));

    container.get(TextureDescriptorService).edit("Bump texture", { bumpName: "ston\\other_bump" });

    expect(service.published.canSave).toBe(false);
    expect(await service.save()).toBe(false);
    expect(files.saves).toHaveLength(0);
  });
});
