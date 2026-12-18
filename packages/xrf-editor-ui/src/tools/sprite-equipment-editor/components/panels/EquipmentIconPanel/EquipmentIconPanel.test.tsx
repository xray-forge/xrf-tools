import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { act } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { inject, Injectable } from "@wirestate/core";
import { EItemsBulkRoute } from "@xrf/ipc/commands/items-bulk";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EItemIconRender } from "@xrf/ipc/types/xrf-item";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { mockIconSettings, mockItem } from "@/core/icons/fixtures/item.mocks";
import {
  mockEquipmentSprite,
  mockEquipmentSpriteMetadata,
  mockEquipmentSpriteOpen,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { EquipmentSlotService } from "@/tools/sprite-equipment-editor/services/equipment-slot";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentIconPanel } from "./EquipmentIconPanel";

/** The instances the container built for the current render, so a test can show a sheet and pick an item on it. */
let rendered: Nullable<{ editor: SpriteEquipmentEditorService; grid: EquipmentGridService }> = null;

function captureRendered(editor: SpriteEquipmentEditorService, grid: EquipmentGridService): void {
  rendered = { editor, grid };
}

/** A service that restores no sheet, which each case shows itself. */
@Injectable()
class TestSpriteEquipmentEditorService extends SpriteEquipmentEditorService {
  public override async onProvision(): Promise<void> {}
}

@Injectable()
class TestEquipmentGridService extends EquipmentGridService {
  public constructor() {
    const editor: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService);

    super(editor);

    captureRendered(editor, this);
  }
}

function renderPanel(sheet: EquipmentSpriteMetadata): ReturnType<typeof renderWithProviders> {
  const result: ReturnType<typeof renderWithProviders> = renderWithProviders(<EquipmentIconPanel />, {
    bindings: [
      AssetService,
      SpriteEquipmentPackerService,
      { token: SpriteEquipmentEditorService, type: "Instance", value: TestSpriteEquipmentEditorService },
      { token: EquipmentGridService, type: "Instance", value: TestEquipmentGridService },
      EquipmentDocumentService,
      EquipmentDraftService,
      EquipmentSheetViewService,
      EquipmentPictureService,
      EquipmentIconService,
      EquipmentSlotService,
    ],
  });

  act(() => void (rendered && mockShownEquipmentSprite(rendered.editor, sheet)));

  return result;
}

const BREAD: EquipmentSprite = mockEquipmentSprite("bread");

/** Answers reading a bread that keeps its own picture, and drawing it. */
function mockAnswers(): void {
  mockIpcCommands({
    [ESpriteEquipmentCommand.READ_ITEMS]: () => ({
      failures: [],
      items: [
        mockIconSettings(mockItem("bread", { iconRender: { kind: EItemIconRender.NEVER }, visual: "meshes\\b.ogf" })),
      ],
    }),
  });
  mockIpcBulkRoutes({ [EItemsBulkRoute.DRAW_ICON]: new Uint8Array([0x89, 0x50]) });
}

describe("EquipmentIconPanel", () => {
  beforeEach(() => {
    resetMockInvoke();
    URL.createObjectURL = jest.fn(() => "blob:icon");
    URL.revokeObjectURL = jest.fn();
  });

  it("asks for an item of a game folder's sheet", () => {
    const { getByText } = renderPanel(mockEquipmentSpriteMetadata({ canCompose: false }));

    expect(getByText(/Only items of a game folder/)).toBeInTheDocument();
  });

  it("changes how the item picked is drawn as a step, and discards it as another", async () => {
    mockAnswers();

    const { findByRole, getByRole, getByText, queryByText } = renderPanel(
      mockEquipmentSpriteMetadata({ sprites: [BREAD] })
    );

    act(() => rendered?.grid.revealSprite(BREAD));

    expect(await findByRole("img", { name: "bread drawn from its model" })).toBeInTheDocument();
    expect(getByText(/Its configs keep the picture it has/)).toBeInTheDocument();
    expect(getByRole("button", { name: "Undo changes" })).toBeDisabled();

    await userEvent.click(getByRole("button", { name: "Warm" }));
    expect(getByText("Changed and not saved yet")).toBeInTheDocument();

    await userEvent.click(getByRole("button", { name: "Undo changes" }));
    expect(queryByText("Changed and not saved yet")).toBeNull();
  });

  it("gives an item sharing a slot one of its own in the nearest free cells, as a step", async () => {
    mockAnswers();

    const OLD_BREAD: EquipmentSprite = mockEquipmentSprite("bread_old");
    const { getByRole, queryByRole, queryByText } = renderPanel(
      mockEquipmentSpriteMetadata({ sprites: [BREAD, OLD_BREAD] })
    );

    act(() => rendered?.grid.revealSprite(OLD_BREAD));

    // Which item a shared slot shows is picked once there is a new sheet to show it.
    expect(queryByText("Shown")).toBeNull();

    await userEvent.click(getByRole("button", { name: "Give its own slot" }));

    expect(rendered?.grid.selectedCell).toEqual([0, 1]);
    expect(queryByRole("button", { name: "Give its own slot" })).toBeNull();
  });

  it("says why nothing is changed of configs patched by DLTX files", async () => {
    mockAnswers();

    const { findByRole, getByRole, getByText } = renderPanel(
      mockEquipmentSpriteMetadata({ open: mockEquipmentSpriteOpen({ isDltx: true }), sprites: [BREAD] })
    );

    act(() => rendered?.grid.revealSprite(BREAD));

    expect(await findByRole("img", { name: "bread drawn from its model" })).toBeInTheDocument();
    expect(getByText(/patched by DLTX files/)).toBeInTheDocument();
    expect(getByRole("button", { name: "Reset icon" })).toBeDisabled();
  });
});
