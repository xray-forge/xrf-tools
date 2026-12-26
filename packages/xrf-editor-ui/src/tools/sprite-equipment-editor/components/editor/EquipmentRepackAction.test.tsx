import { describe, expect, it } from "@jest/globals";
import { RenderResult, waitFor } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Injectable } from "@wirestate/core";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { mockEquipmentSpriteMetadata, mockEquipmentSpriteOpen } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentRepackAction } from "./EquipmentRepackAction";

const seed: { repackSourcePath: Nullable<string>; metadata: EquipmentSpriteMetadata } = {
  repackSourcePath: null,
  metadata: mockEquipmentSpriteMetadata(),
};

let rendered: Nullable<SpriteEquipmentEditorService> = null;

function captureRendered(service: SpriteEquipmentEditorService): void {
  rendered = service;
}

/**
 * Subclassed, because the container provisions only the instances it creates itself.
 */
@Injectable()
class TestSpriteEquipmentEditorService extends SpriteEquipmentEditorService {
  public override async onProvision(): Promise<void> {}

  public constructor() {
    super();

    mockShownEquipmentSprite(this, seed.metadata);
    this.repackSourcePath = seed.repackSourcePath;

    captureRendered(this);
  }
}

function renderAction(
  repackSourcePath: Nullable<string>,
  metadata: Partial<EquipmentSpriteMetadata> = {}
): RenderResult {
  seed.repackSourcePath = repackSourcePath;
  seed.metadata = mockEquipmentSpriteMetadata(metadata);

  return renderWithProviders(<EquipmentRepackAction />, {
    bindings: [
      AssetService,
      SpriteEquipmentPackerService,
      { token: SpriteEquipmentEditorService, type: "Instance", value: TestSpriteEquipmentEditorService },
    ],
  });
}

describe("EquipmentRepackAction", () => {
  it("withholds repacking when there is nothing to rebuild from", () => {
    const { getByRole, getByTitle } = renderAction(null);

    expect(getByRole("button", { name: /Repack/ })).toBeDisabled();
    // The tooltip gives the reason.
    expect(getByTitle("No unpacked icons beside the sprite")).toBeInTheDocument();
  });

  it("withholds repacking a sheet that was not opened from files", () => {
    // A sheet read from a game tree has no config path, and an archived one has no path at all, so neither can be
    // repacked.
    const { getByRole, getByTitle } = renderAction("C:\\game\\equipment", {
      open: mockEquipmentSpriteOpen({
        sheet: { kind: "asset", reference: "ui\\ui_icon_equipment" },
        config: { kind: "asset", logicalPath: "configs\\system.ltx" },
      }),
    });

    expect(getByRole("button", { name: /Repack/ })).toBeDisabled();
    expect(getByTitle("This sheet was not opened from files a repack can write")).toBeInTheDocument();
  });

  it("names both paths before overwriting anything", async () => {
    const { getByRole, findByText } = renderAction("C:\\game\\equipment");

    await userEvent.click(getByRole("button", { name: /Repack/ }));

    // The dialog names both what is read and what is overwritten.
    expect(await findByText("C:\\game\\equipment")).toBeInTheDocument();
    expect(await findByText("C:\\game\\equipment.dds")).toBeInTheDocument();
    expect(getByRole("button", { name: "Repack" })).toBeInTheDocument();
  });

  it("does not repack when the confirmation is dismissed", async () => {
    const { getByRole, queryByRole } = renderAction("C:\\game\\equipment");

    await userEvent.click(getByRole("button", { name: /Repack/ }));
    await userEvent.click(getByRole("button", { name: "Cancel" }));

    // The dialog closes with a transition.
    await waitFor(() => expect(queryByRole("button", { name: "Repack" })).not.toBeInTheDocument());

    // Checked by state, because `@BoundAction()` makes the method read-only and it cannot be spied on. A repack that
    // ran would have left a timestamp or an error.
    expect((rendered as SpriteEquipmentEditorService).repackedAt).toBeNull();
    expect((rendered as SpriteEquipmentEditorService).spriteImage.error).toBeNull();
    expect((rendered as SpriteEquipmentEditorService).spriteImage.isLoading).toBe(false);
  });
});
