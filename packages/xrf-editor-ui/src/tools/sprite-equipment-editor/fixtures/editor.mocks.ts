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

/** Cells on each side of a shown sheet. */
const SHOWN_CELLS: number = 20;

/**
 * Puts a sheet and its decoded picture on the editor as a restore would, the opening owned so a close releases it.
 *
 * @param service - Editor to show the sheet.
 * @param metadata - What the backend says of it.
 * @param sessionId - Identity of its opening.
 * @returns What is on screen.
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
 * Answers reading and saving how items are drawn as configs would.
 *
 * @param saved - How the configs draw each item saved, by section; saves are kept in it.
 * @param visual - The model every item names.
 * @param follows - The sections each item is drawn as while its own says nothing, by item.
 * @returns The commands to answer.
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
