import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { CommandBus } from "@wirestate/core";
import { resetMockInvoke } from "@xrf/ipc/testing";

import { IPanelSetActiveCommand, PANEL_SET_ACTIVE_COMMAND } from "@/core/shell/panels/panel-messages";
import { mockTexturesEditor } from "@/tools/textures-editor/fixtures/editor.mocks";
import { ETexturePanelId } from "@/tools/textures-editor/lib/panels/texture-panel-id";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

import { TextureDescriptorService } from "./texture-descriptor.service";

async function mockDescriptor(): Promise<{
  document: TextureDocumentService;
  opened: Array<IPanelSetActiveCommand>;
  service: TextureDescriptorService;
}> {
  const { container } = await mockTexturesEditor();
  const opened: Array<IPanelSetActiveCommand> = [];
  const service: TextureDescriptorService = container.get(TextureDescriptorService);
  const document: TextureDocumentService = container.get(TextureDocumentService);

  container.get(CommandBus).register(PANEL_SET_ACTIVE_COMMAND, (command: IPanelSetActiveCommand) => {
    opened.push(command);
  });
  container.provision();

  await waitFor(() => expect(service.vocabulary.isReady).toBe(true));

  return { document, opened, service };
}

describe("TextureDescriptorService", () => {
  beforeEach(() => resetMockInvoke());

  afterEach(() => {
    jest.useRealTimers();
  });

  it("names a field's change after the field", async () => {
    const { document, service } = await mockDescriptor();

    service.edit("Detail scale", { detailScale: 2 });

    expect(document.form?.detailScale).toBe(2);
    expect(document.document.history.undoLabel).toBe("Change Detail scale");
  });

  it("opens the form on the fields an undo changed, marked for a moment", async () => {
    // The form may be closed while another panel is open, and an undo of a field must still show it.
    const { document, opened, service } = await mockDescriptor();

    service.edit("Detail scale", { detailScale: 2 });
    jest.useFakeTimers();
    document.document.history.undo();

    expect(opened).toEqual([{ panelId: ETexturePanelId.DESCRIPTOR, side: "right" }]);
    expect(service.revealed).toEqual(["detailScale"]);

    jest.advanceTimersByTime(TextureDescriptorService.REVEAL_DURATION);

    expect(service.revealed).toBeNull();
  });
});
