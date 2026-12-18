import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { resetMockInvoke } from "@xrf/ipc/testing";
import { TextureDescription, TextureMakeBumpOutcome } from "@xrf/ipc/types/xrf-editor-textures";
import { EGenerateBumpFormat } from "@xrf/ipc/types/xrf-texture";

import { MOCK_TEXTURE, mockTextureVocabulary } from "@/core/textures/fixtures/texture.mocks";
import { mockTexturesEditor, mockWritableTexture } from "@/tools/textures-editor/fixtures/editor.mocks";
import { TextureDescriptorService } from "@/tools/textures-editor/services/texture-descriptor";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

import { ITextureBumpSources, TextureBumpService } from "./texture-bump.service";

const SOURCES: ITextureBumpSources = {
  format: EGenerateBumpFormat.BC3,
  gloss: { kind: "constant", level: 0.5 },
  height: "C:\\work\\wall_height.png",
  normalMap: null,
  virtualHeight: 0.05,
};

function mockOutcome(overrides: Partial<TextureMakeBumpOutcome> = {}): TextureMakeBumpOutcome {
  return {
    bump: "C:\\gamedata\\textures\\ston\\ston_beton05_bump.dds",
    companion: "C:\\gamedata\\textures\\ston\\ston_beton05_bump#.dds",
    glossPower: 0.5,
    isGlossTooDark: false,
    outcome: "completed",
    ...overrides,
  };
}

async function mockService(
  outcome: TextureMakeBumpOutcome = mockOutcome(),
  description: TextureDescription = mockWritableTexture()
): Promise<{
  bumpService: TextureBumpService;
  documentService: TextureDocumentService;
}> {
  const { container } = await mockTexturesEditor(description, { [ETexturesCommand.MAKE_BUMP]: outcome });
  const documentService: TextureDocumentService = container.get(TextureDocumentService);

  container.provision();

  await waitFor(() => expect(container.get(TextureDescriptorService).vocabulary.isReady).toBe(true));

  return { bumpService: container.get(TextureBumpService), documentService };
}

describe("TextureBumpService", () => {
  beforeEach(() => resetMockInvoke());

  it("writes the pair beside the texture, without being told where", async () => {
    // The pair belongs to the texture that is open and its two names are derived, so there is no destination to get
    // wrong. The backend appends `_bump` and `_bump#` to what this answers.
    const { bumpService } = await mockService();

    expect(bumpService.destination).toBe("C:\\gamedata\\textures\\ston\\ston_beton05");
    expect(bumpService.canGenerate).toBe(true);
  });

  it("cannot generate for a texture served out of an archive", async () => {
    const { bumpService } = await mockService(mockOutcome(), mockWritableTexture({ targets: null }));

    expect(bumpService.destination).toBeNull();
    expect(bumpService.canGenerate).toBe(false);
  });

  it("points the descriptor at the pair it wrote as one step, and leaves it unsaved", async () => {
    // The pair is on disk the moment the run finishes; the descriptor naming it is not. That gap is the one state a
    // generation leaves behind, and it is an ordinary save away from closing.
    const { bumpService, documentService } = await mockService();

    expect(documentService.document.unsavedCount).toBe(0);

    await bumpService.run(SOURCES);

    expect(documentService.form?.bumpName).toBe(`${MOCK_TEXTURE}_bump`);
    expect(documentService.form?.bumpMode).toBe(mockTextureVocabulary().bumpModeUse);
    expect(Object.keys(documentService.fields.changes)).toEqual(expect.arrayContaining(["bumpMode", "bumpName"]));
    expect(documentService.document.history.undoLabel).toBe("Use the generated bump pair");

    documentService.document.history.undo();

    expect(documentService.form?.bumpName).toBe("");
  });

  it("touches the descriptor for a run that was stopped", async () => {
    // A cancelled generation wrote neither half, so pointing a descriptor at a pair that is not there would be worse
    // than doing nothing.
    const { bumpService, documentService } = await mockService(mockOutcome({ outcome: "cancelled" }));

    await bumpService.run(SOURCES);

    expect(documentService.form?.bumpName).toBe("");
    expect(documentService.document.unsavedCount).toBe(0);
  });
});
