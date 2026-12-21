import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, RenderResult, waitFor } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container } from "@wirestate/core";
import { flowResult } from "@wirestate/mobx";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { IpcCommandMocks, resetMockInvoke } from "@xrf/ipc/testing";
import {
  TextureDescription,
  TextureEncodingComparison,
  TextureMakeBumpOutcome,
} from "@xrf/ipc/types/xrf-editor-textures";
import { EGenerateBumpFormat } from "@xrf/ipc/types/xrf-texture";
import { Nullable } from "@xrf/types";

import { ActiveDocumentService, IToolDocument } from "@/core/editing";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";
import { MOCK_TEXTURE, mockTextureEncodingComparison } from "@/core/textures/fixtures/texture.mocks";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { deferred } from "@/fixtures/utils/promise";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockTexturesEditor, mockWritableTexture } from "@/tools/textures-editor/fixtures/editor.mocks";
import { ITextureBumpSources, TextureBumpService } from "@/tools/textures-editor/services/texture-bump";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";
import { TextureEncodingService } from "@/tools/textures-editor/services/texture-encoding";

import { TexturesEditorWorkspace } from "./TexturesEditorWorkspace";

const SOURCES: ITextureBumpSources = {
  format: EGenerateBumpFormat.BC3,
  gloss: { kind: "constant", level: 0.5 },
  height: "C:\\work\\wall_height.png",
  normalMap: null,
  virtualHeight: 0.05,
};

async function renderWorkspace(
  description: TextureDescription = mockWritableTexture(),
  responses: IpcCommandMocks = {}
): Promise<{
  render: RenderResult;
  container: Container;
  documentService: TextureDocumentService;
  selectionService: TextureSelectionService;
}> {
  const { container } = await mockTexturesEditor(description, responses);

  // On the editor's own route: the toolbar names its back control after the tool it resolves from the path,
  // so off-route there is no way back to click.
  const render: RenderResult = renderWithProviders(<TexturesEditorWorkspace />, {
    container,
    route: "/textures-editor",
  });

  await act(async () => {
    await Promise.resolve();
  });

  return {
    container,
    documentService: container.get(TextureDocumentService),
    render,
    selectionService: container.get(TextureSelectionService),
  };
}

function edit(service: TextureDocumentService): void {
  act(() =>
    service.document.edit("Change Bump texture", () => service.fields.change({ bumpName: "ston\\other_bump" }))
  );
}

describe("TexturesEditorWorkspace", () => {
  beforeEach(() => resetMockInvoke());

  it("has the texture's document open whichever panel is on screen", async () => {
    // A save, and the prompt protecting it, act on the document, which no panel makes.
    const { documentService } = await renderWorkspace();

    expect(documentService.form).not.toBeNull();
  });

  it("hands the shell its document, which undoes, redoes and saves what an undo left", async () => {
    const { container, documentService } = await renderWorkspace();
    const active: Nullable<IToolDocument> = container.get(ActiveDocumentService).document;
    const lifecycle: ToolLifecycleService = container.get(ToolLifecycleService);

    edit(documentService);

    expect(lifecycle.unsavedCount).toBe(1);

    act(() => active?.history.undo());

    expect(lifecycle.unsavedCount).toBe(0);

    act(() => active?.history.redo());

    await act(async () => {
      expect(await active?.save()).toBe(true);
    });

    expect(lifecycle.unsavedCount).toBe(0);
    expect(documentService.form?.bumpName).toBe("ston\\other_bump");
  });

  it("closes the texture without a word when nothing is pending", async () => {
    const { render, selectionService } = await renderWorkspace();

    await userEvent.click(render.getByRole("button", { name: "Back to Textures editor" }));

    expect(selectionService.selected.value).toBeNull();
  });

  it("asks before closing a texture with edits in hand", async () => {
    const { documentService, render, selectionService } = await renderWorkspace();

    edit(documentService);

    await userEvent.click(render.getByRole("button", { name: "Back to Textures editor" }));

    expect(render.getByText("Leave without saving?")).toBeInTheDocument();
    expect(selectionService.selected.value).not.toBeNull();

    await userEvent.click(render.getByText("Discard and leave"));

    expect(selectionService.selected.value).toBeNull();
  });

  it("offers to save on the way out", async () => {
    const { documentService, render, selectionService } = await renderWorkspace();

    edit(documentService);

    await userEvent.click(render.getByRole("button", { name: "Back to Textures editor" }));
    await userEvent.click(render.getByText("Save and leave"));

    await waitFor(() => expect(selectionService.selected.value).toBeNull());
  });

  it("offers only discarding for a texture served out of an archive", async () => {
    // There is no file to replace, so a save button would be a promise the editor cannot keep.
    const { documentService, render } = await renderWorkspace(mockWritableTexture({ targets: null }));

    edit(documentService);

    await userEvent.click(render.getByRole("button", { name: "Back to Textures editor" }));

    expect(render.getByText("Leave without saving?")).toBeInTheDocument();
    expect(render.queryByText("Save and leave")).not.toBeInTheDocument();
  });

  it("stays open while a bump pair is being generated", async () => {
    // The pair is written beside the texture when the job finishes, and the descriptor is pointed at it only while the
    // editor is still there to take the edit.
    const answer = deferred<TextureMakeBumpOutcome>();
    const {
      container,
      render: { getByRole },
      selectionService,
    } = await renderWorkspace(mockWritableTexture(), { [ETexturesCommand.MAKE_BUMP]: () => answer.promise });
    const lifecycle: ToolLifecycleService = container.get(ToolLifecycleService);

    let generation: Promise<void> = Promise.resolve();

    act(() => {
      generation = flowResult(container.get(TextureBumpService).run(SOURCES));
    });

    await waitFor(() => expect(lifecycle.isBusy).toBe(true));

    await userEvent.click(getByRole("button", { name: "Back to Textures editor" }));

    expect(selectionService.selected.value).not.toBeNull();

    await act(async () => {
      answer.resolve({
        bump: `C:\\gamedata\\textures\\${MOCK_TEXTURE}_bump.dds`,
        companion: `C:\\gamedata\\textures\\${MOCK_TEXTURE}_bump#.dds`,
        glossPower: 0.5,
        isGlossTooDark: false,
        outcome: "completed",
      });

      await generation;
    });

    expect(lifecycle.isBusy).toBe(false);
  });

  it("stays open while encodings are being compared", async () => {
    const answer = deferred<TextureEncodingComparison>();
    const {
      container,
      render: { getByRole },
      selectionService,
    } = await renderWorkspace(mockWritableTexture(), { [ETexturesCommand.COMPARE_ENCODINGS]: () => answer.promise });
    const lifecycle: ToolLifecycleService = container.get(ToolLifecycleService);

    let comparison: Promise<void> = Promise.resolve();

    act(() => {
      comparison = flowResult(container.get(TextureEncodingService).run(null));
    });

    await waitFor(() => expect(lifecycle.isBusy).toBe(true));

    await userEvent.click(getByRole("button", { name: "Back to Textures editor" }));

    expect(selectionService.selected.value).not.toBeNull();

    await act(async () => {
      answer.resolve(mockTextureEncodingComparison());

      await comparison;
    });

    expect(lifecycle.isBusy).toBe(false);
  });
});
