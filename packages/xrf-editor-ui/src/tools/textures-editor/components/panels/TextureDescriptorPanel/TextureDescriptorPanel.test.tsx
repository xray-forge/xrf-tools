import { describe, expect, it, jest } from "@jest/globals";
import { act, fireEvent, RenderResult, waitFor } from "@testing-library/react";
import { Binding, Container } from "@wirestate/core";
import { resetMockInvoke } from "@xrf/ipc/testing";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";

import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import {
  mockTextureEditorCommands,
  mockTexturesEditor,
  mockWritableTexture,
} from "@/tools/textures-editor/fixtures/editor.mocks";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";
import { TEXTURES_EDITOR_TOOL } from "@/tools/textures-editor/tool";

import { TextureDescriptorPanel } from "./TextureDescriptorPanel";

async function renderPanel(
  description: TextureDescription
): Promise<{ render: RenderResult; service: TextureDocumentService }> {
  resetMockInvoke();

  const { container } = await mockTexturesEditor(description);
  const render: RenderResult = renderWithProviders(<TextureDescriptorPanel />, { container });

  // The render provisions the container, and the vocabulary it asks for arrives a microtask later. Settling that
  // inside `act` is what keeps the panel's first real paint a React update the test owns.
  await settle();

  return { render, service: container.get(TextureDocumentService) };
}

function edit(service: TextureDocumentService, bumpName: string): void {
  act(() => service.document.edit("Change Bump texture", () => service.fields.change({ bumpName })));
}

/** Let every already-resolved promise land, with React holding the batch. */
async function settle(): Promise<void> {
  await act(async () => {
    await Promise.resolve();
  });
}

function describedTexture(overrides: Partial<TextureDescription> = {}): TextureDescription {
  return mockWritableTexture({
    form: {
      borderColor: 0,
      bumpMode: 1,
      bumpName: "ston\\ston_beton05_bump",
      detailName: "",
      detailScale: 1,
      extNormalMapName: "",
      fadeAmount: 0,
      fadeColor: 0,
      fadeDelay: 0,
      flags: 1,
      format: 4,
      height: 512,
      material: 0,
      materialWeight: 0,
      mipFilter: 1,
      textureType: 0,
      virtualHeight: 0.05,
      width: 512,
    },
    hasDescriptor: true,
    ...overrides,
  });
}

describe("TextureDescriptorPanel", () => {
  it("shows the descriptor's own values under the names the sdk gives them", async () => {
    const { render } = await renderPanel(describedTexture());

    await waitFor(() => expect(render.getByTestId("texture-field-format")).toBeTruthy());

    // The stored numbers are shown as `tfDXT5` and `ttImage` rather than as 4 and 0, and the flag word as its bits.
    expect(render.getByTestId("texture-field-format").textContent).toContain("tfDXT5");
    expect(render.getByTestId("texture-field-texture-type").textContent).toContain("ttImage");
    expect(
      (render.getByTestId("texture-flag-flGenerateMipMaps").querySelector("input") as HTMLInputElement).checked
    ).toBe(true);
    expect((render.getByTestId("texture-flag-flHasAlpha").querySelector("input") as HTMLInputElement).checked).toBe(
      false
    );
  });

  it("keeps save and discard closed until something is changed", async () => {
    const { render, service } = await renderPanel(describedTexture());

    await waitFor(() => expect(render.getByTestId("texture-descriptor-save")).toBeTruthy());

    expect((render.getByTestId("texture-descriptor-save") as HTMLButtonElement).disabled).toBe(true);

    edit(service, "ston\\other_bump");

    await waitFor(() =>
      expect((render.getByTestId("texture-descriptor-save") as HTMLButtonElement).disabled).toBe(false)
    );
    expect((render.getByTestId("texture-descriptor-discard") as HTMLButtonElement).disabled).toBe(false);
  });

  it("makes a typed name a step named after its field", async () => {
    const { render, service } = await renderPanel(describedTexture());

    await waitFor(() => expect(render.getByTestId("texture-field-bump-name")).toBeTruthy());

    fireEvent.change(render.getByTestId("texture-field-bump-name").querySelector("input") as HTMLInputElement, {
      target: { value: "ston\\other_bump" },
    });

    await waitFor(() => expect(service.form?.bumpName).toBe("ston\\other_bump"));
    expect(service.document.history.undoLabel).toBe("Change Bump texture");
  });

  it("marks and scrolls to the field an undo changed, without taking focus from where it is", async () => {
    // Focus on the field would hand the next Cmd+Z to the text field's own undo rather than the editor's.
    const { render, service } = await renderPanel(describedTexture());
    const scroll = jest.mocked(HTMLElement.prototype.scrollIntoView);

    scroll.mockClear();

    await waitFor(() => expect(render.getByTestId("texture-field-detail-name")).toBeTruthy());

    act(() => service.document.edit("Change Detail texture", () => service.fields.change({ detailName: "detail" })));
    act(() => service.document.history.undo());

    const row: Element | null = render.getByTestId("texture-field-detail-name").closest('[id$="-detailName"]');

    expect(scroll.mock.contexts).toEqual([row]);
    expect(row?.className).toContain("bg-action-selected");
    expect(document.activeElement).toBe(document.body);
  });

  it("sets one flag bit without touching the rest of the word", async () => {
    const { render, service } = await renderPanel(describedTexture());

    await waitFor(() => expect(render.getByTestId("texture-flag-flHasAlpha")).toBeTruthy());

    await act(async () =>
      fireEvent.click(render.getByTestId("texture-flag-flHasAlpha").querySelector("input") as HTMLInputElement)
    );

    // `flGenerateMipMaps` was set and stays set.
    await waitFor(() => expect(service.form?.flags).toBe(1 | (1 << 25)));
  });

  it("applies the sdk's defaults for a chosen texture type", async () => {
    const { render, service } = await renderPanel(describedTexture());

    await waitFor(() => expect(render.getByTestId("texture-field-texture-type")).toBeTruthy());

    // Through the select's native input, as autofill sets it, so no menu is left closing after the test.
    fireEvent.change(render.getByTestId("texture-field-texture-type").querySelector("input") as HTMLInputElement, {
      target: { value: "4" },
    });

    // The mock terrain change clears `flGenerateMipMaps`, sets `flImplicitLighted` and takes `tfDXT1`.
    await waitFor(() => expect(service.form?.textureType).toBe(4));
    expect(service.form?.flags).toBe(1 << 24);
    expect(service.form?.format).toBe(0);
    expect(service.form?.mipFilter).toBe(1);
  });

  it("shows width and height read-only, because the dds header is the authority", async () => {
    const { render } = await renderPanel(describedTexture());

    await waitFor(() => expect(render.getByTestId("texture-field-width")).toBeTruthy());

    expect((render.getByTestId("texture-field-width").querySelector("input") as HTMLInputElement).readOnly).toBe(true);
    expect((render.getByTestId("texture-field-height").querySelector("input") as HTMLInputElement).readOnly).toBe(true);
  });

  it("says a texture out of an archive cannot be written, and offers no save", async () => {
    const { render, service } = await renderPanel(describedTexture({ targets: null }));

    await waitFor(() => expect(render.getByTestId("texture-descriptor-save")).toBeTruthy());

    edit(service, "ston\\other_bump");

    await waitFor(() =>
      expect((render.getByTestId("texture-descriptor-save") as HTMLButtonElement).disabled).toBe(true)
    );
    expect(render.container.textContent).toContain("served out of an archive");
  });

  it("offers to author a descriptor for a texture that has none", async () => {
    const { render } = await renderPanel(describedTexture({ hasDescriptor: false }));

    await waitFor(() => expect(render.getByTestId("texture-field-format")).toBeTruthy());

    expect(render.container.textContent).toContain("No .thm sits beside this texture");
  });

  it("says what it would show when nothing is selected", async () => {
    resetMockInvoke();
    mockTextureEditorCommands(describedTexture());

    const runtime = await TEXTURES_EDITOR_TOOL.load?.();
    const container: Container = mockContainer([...((runtime?.container?.bindings ?? []) as Array<Binding>)]);
    const render: RenderResult = renderWithProviders(<TextureDescriptorPanel />, { container });

    await settle();

    expect(render.container.textContent).toContain("No texture selected");
  });
});
