import { beforeEach, describe, expect, it } from "@jest/globals";
import { act } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Injectable } from "@wirestate/core";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { ESpriteEquipmentBulkRoute } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteMetadata, SpriteEquipmentComposeRequest } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import {
  mockEquipmentDraftEntry,
  mockEquipmentSheetDraft,
  mockEquipmentSpriteMetadata,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockImageLoading } from "@/fixtures/mocks/image.mocks";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDraftPanel } from "./EquipmentDraftPanel";

/** The instance the container built for the current render, so a test can show a sheet in it. */
let rendered: Nullable<SpriteEquipmentEditorService> = null;

function captureRendered(service: SpriteEquipmentEditorService): void {
  rendered = service;
}

/** A service that restores no sheet, which each case shows itself. */
@Injectable()
class TestSpriteEquipmentEditorService extends SpriteEquipmentEditorService {
  public override async onProvision(): Promise<void> {}

  public constructor() {
    super();

    captureRendered(this);
  }
}

function renderPanel(sheet: EquipmentSpriteMetadata): ReturnType<typeof renderWithProviders> {
  const result: ReturnType<typeof renderWithProviders> = renderWithProviders(<EquipmentDraftPanel />, {
    bindings: [
      AssetService,
      SpriteEquipmentPackerService,
      { token: SpriteEquipmentEditorService, type: "Instance", value: TestSpriteEquipmentEditorService },
      EquipmentGridService,
      EquipmentDocumentService,
      EquipmentDraftService,
      EquipmentSheetViewService,
      EquipmentPictureService,
    ],
  });

  act(() => void mockShownEquipmentSprite(rendered as SpriteEquipmentEditorService, sheet));

  return result;
}

beforeEach(() => resetMockInvoke());

describe("EquipmentDraftPanel", () => {
  it("offers to make nothing from a sheet that is no inventory's", () => {
    const { getByText, queryByRole } = renderPanel(mockEquipmentSpriteMetadata({ canCompose: false }));

    expect(getByText(/Only the inventory sheet of a game folder/)).toBeInTheDocument();
    expect(queryByRole("button", { name: "Make new sheet" })).toBeNull();
  });

  it("says what a finer sheet needs in the configs, and offers to save it, once it is made", async () => {
    mockIpcCommands({
      [ESpriteEquipmentCommand.COMPOSE_SPRITE]: ({ request }: { request: SpriteEquipmentComposeRequest }) => ({
        draft: mockEquipmentSheetDraft(request.sheetId, {
          density: request.density,
          entries: [mockEquipmentDraftEntry("wpn_ak74")],
        }),
        outcome: EJobOutcome.COMPLETED,
        sessionId: request.sessionId,
      }),
    });
    mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: new Uint8Array([0x89, 0x50]) });
    mockImageLoading();

    const { findByRole, findByText, getByRole, queryByRole } = renderPanel(mockEquipmentSpriteMetadata());

    expect(queryByRole("button", { name: "Discard new sheet" })).toBeNull();

    await userEvent.click(getByRole("button", { name: "100" }));
    await userEvent.click(getByRole("button", { name: "Make new sheet" }));

    expect(await findByRole("button", { name: "Discard new sheet" })).toBeEnabled();
    expect(await findByText(/icon_cell_size = 100 in \[inventory\]/)).toBeInTheDocument();
  });
});
