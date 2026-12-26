import { AsyncState } from "@xrf/async";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { IpcCommandMocks } from "@xrf/ipc/testing";
import {
  EquipmentItemsRead,
  EquipmentItemsSaved,
  EquipmentSpriteMetadata,
  SpriteEquipmentSaveRequest,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig, ItemRenderChange } from "@xrf/ipc/types/xrf-icon-renderer";

import { mockIconSettings, mockItem } from "@/core/icons/fixtures/item.mocks";
import { mockCommandAnswer } from "@/core/operations/fixtures/command-operation.mocks";
import { mockHeldSessionRoot } from "@/core/session/fixtures/session-root.mocks";
import { mockEquipmentSpriteMetadata } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Columns and rows of the shown sheet.
 */
const SHOWN_CELLS: number = 20;

/**
 * Shows a sheet with its decoded picture in the editor, as if it was restored.
 *
 * @param service - Editor to show the sheet in.
 * @param metadata - Metadata of the sheet.
 * @param sessionId - Session that holds the sheet, which a close releases.
 * @returns The sheet on screen.
 */
export function mockShownEquipmentSprite(
  service: SpriteEquipmentEditorService,
  metadata: EquipmentSpriteMetadata = mockEquipmentSpriteMetadata(),
  sessionId: string = "fixture-session"
): IOpenEquipmentSprite {
  const side: number = SHOWN_CELLS * metadata.cellSize;
  const shown: IOpenEquipmentSprite = { sessionId, metadata, image: new Image(side, side) };

  shown.image.src = "blob:sheet";

  mockHeldSessionRoot(service.sprite, { revision: 0, sessionId, value: metadata });
  mockCommandAnswer(service.picture, AsyncState.ready(shown));

  return shown;
}

/**
 * Creates commands that read and save how items are drawn, as configs would.
 *
 * @param saved - Render settings of each saved item, by section; saves are added to it.
 * @param visual - Model of every item.
 * @param follows - Sections each item follows when its own section sets nothing, by item.
 * @returns The mocked commands.
 */
export function mockItemCommands(
  saved: Map<string, IconRenderConfig>,
  visual: string | null = "meshes\\item.ogf",
  follows: Record<string, Array<string>> = {}
): IpcCommandMocks {
  function read({ sections }: { sections: Array<string> }): EquipmentItemsRead {
    return {
      failures: [],
      items: sections.map((section: string) =>
        mockIconSettings(
          mockItem(section, { visual }),
          [section, ...(follows[section] ?? [])].map((it: string) => saved.get(it)).find(Boolean),
          follows[section]
        )
      ),
    };
  }

  return {
    [ESpriteEquipmentCommand.READ_ITEMS]: read,
    [ESpriteEquipmentCommand.SAVE_ITEMS]: ({
      request,
    }: {
      request: SpriteEquipmentSaveRequest;
    }): EquipmentItemsSaved => {
      request.renders.forEach(({ render, section }: ItemRenderChange) => saved.set(section, render));

      return { files: ["configs\\weapons.ltx"], read: read({ sections: request.sections }) };
    },
  };
}
