import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { act } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { inject, Injectable } from "@wirestate/core";
import { EItemsCommand } from "@xrf/ipc/commands/items";
import { EItemsBulkRoute } from "@xrf/ipc/commands/items-bulk";
import { mockInvoke, mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EItemIconRender } from "@xrf/ipc/types/xrf-item";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { mockIconSettings, mockItem } from "@/core/icons/fixtures/item.mocks";
import { mockEquipmentSprite, mockEquipmentSpriteMetadata } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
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
      EquipmentDraftService,
      EquipmentSheetViewService,
      EquipmentIconService,
    ],
  });

  act(() => void (rendered && mockShownEquipmentSprite(rendered.editor, sheet)));

  return result;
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

  it("changes how the item picked is drawn and saves it", async () => {
    mockIpcCommands({
      [EItemsCommand.READ_ICON]: () =>
        mockIconSettings(mockItem("bread", { iconRender: { kind: EItemIconRender.NEVER }, visual: "meshes\\b.ogf" })),
      [EItemsCommand.SAVE_ICON_RENDER]: () => ({ path: "configs\\food.ltx", section: "icon_bread" }),
    });
    mockIpcBulkRoutes({ [EItemsBulkRoute.DRAW_ICON]: new Uint8Array([0x89, 0x50]) });

    const sprite = mockEquipmentSprite("bread");
    const { findByRole, getByRole, getByText } = renderPanel(mockEquipmentSpriteMetadata({ sprites: [sprite] }));

    act(() => rendered?.grid.revealSprite(sprite));

    expect(await findByRole("img", { name: "bread drawn from its model" })).toBeInTheDocument();
    expect(getByText(/Its configs keep the picture it has/)).toBeInTheDocument();
    expect(getByRole("button", { name: "Save to configs" })).toBeDisabled();

    await userEvent.click(getByRole("button", { name: "Warm" }));
    expect(getByText("Changed and not saved yet")).toBeInTheDocument();

    await userEvent.click(getByRole("button", { name: "Save to configs" }));
    expect(mockInvoke.mock.calls.map(([command]) => command)).toContain(EItemsCommand.SAVE_ICON_RENDER);
  });
});
