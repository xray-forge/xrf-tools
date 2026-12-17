import { AsyncState } from "@xrf/async";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";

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
