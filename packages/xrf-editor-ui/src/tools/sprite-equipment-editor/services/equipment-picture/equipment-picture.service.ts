import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { RefObservable } from "@wirestate/mobx";
import { call, LeadingFlow, TFlow } from "@xrf/flow";
import { fetchBulk } from "@xrf/ipc";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import { spriteEquipmentBulkRoutes } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { SessionScopeService } from "@xrf/ipc/session";
import { EquipmentPastedPictureMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { IEquipmentSheetLayer, isSameRect } from "@/core/sprite-equipment/lib";
import { EquipmentDocumentService, IEquipmentPaste } from "@/tools/sprite-equipment-editor/services/equipment-document";

/**
 * Slot to paste over: its items, and its size in pixels of the shown sheet.
 */
export interface IEquipmentPictureSlot {
  sections: ReadonlyArray<string>;
  width: number;
  height: number;
}

/**
 * Service that holds the pictures pasted over the open sheet's slots.
 *
 * Each is read once and kept while the tool is open, because undo and redo can bring any paste back. The backend holds
 * each in a session of the tool's scope, so leaving the tool releases them all.
 */
@Injectable()
export class EquipmentPictureService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Last paste. */
  public readonly pasting: CommandOperation<EquipmentPastedPictureMetadata> = new CommandOperation(this.log);

  /** Decoded pictures, by id. */
  @RefObservable()
  private images: ReadonlyMap<SessionId, HTMLImageElement> = new Map();

  public constructor(
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly assetService: AssetService = inject(AssetService),
    private readonly scopeService: SessionScopeService = inject(SessionScopeService)
  ) {}

  @OnDeactivation()
  public onDeactivation(): void {
    const held: Array<SessionId> = [...this.images.keys()];

    for (const image of this.images.values()) {
      this.assetService.release(image.src);
    }

    this.images = new Map();

    if (held.length > 0) {
      spriteEquipmentCommands.closePictures(held).catch((error: unknown) => {
        this.log.error("Failed to let go of pasted pictures:", error);
      });
    }
  }

  /**
   * Pastes the clipboard's picture, scaled to fit the slot, over every item of the slot as one step.
   *
   * @param slot - Slot to paste over.
   */
  @LeadingFlow()
  public *paste(slot: IEquipmentPictureSlot): TFlow {
    const { height, sections, width } = slot;
    const pictureId: SessionId = crypto.randomUUID();
    const completion: TCommandCompletion<EquipmentPastedPictureMetadata> = yield* this.pasting.run({
      command: async () => {
        await this.scopeService.bind(pictureId);

        return spriteEquipmentCommands.pastePicture({ height, sessionId: pictureId, width });
      },
      failure: "Could not paste a picture",
      name: "Paste picture",
      subject: sections.join(", "),
    });

    if (completion.error !== null) {
      return;
    }

    const png: ArrayBuffer = yield* call(fetchBulk(spriteEquipmentBulkRoutes.readPastedPicture(pictureId)));
    const image: HTMLImageElement = yield* call(this.assetService.createImage(new Blob([png], { type: "image/png" })));

    this.images = new Map([...this.images, [pictureId, image]]);
    this.documentService.document.step(`Paste a picture over the slot of ${sections[0]}`, () =>
      this.documentService.pastes.change(
        Object.fromEntries(sections.map((section: string) => [section, { pictureId }]))
      )
    );
  }

  /**
   * Returns the picture pasted over an item's slot.
   *
   * @param section - Section of the item.
   * @returns The paste, or null when there is none.
   */
  public findPaste(section: string): Nullable<IEquipmentPaste> {
    return this.documentService.document.source ? this.documentService.pastes.get(section) : null;
  }

  /**
   * Lists the pasted pictures as layers of the sheet, one per picture and slot.
   *
   * @param sprites - Every item of the sheet, at the cells it is shown in.
   * @returns The layers of the pictures already read.
   */
  public listLayers(sprites: ReadonlyArray<EquipmentSprite>): Array<IEquipmentSheetLayer> {
    const layers: Array<IEquipmentSheetLayer> = [];

    for (const { cells, section } of sprites) {
      const paste: Nullable<IEquipmentPaste> = this.findPaste(section);
      const image: Maybe<HTMLImageElement> = paste ? this.images.get(paste.pictureId) : undefined;

      if (image && !layers.some((layer: IEquipmentSheetLayer) => isSameLayer(layer, cells, image))) {
        layers.push({ cells, crop: null, image });
      }
    }

    return layers;
  }
}

function isSameLayer(layer: IEquipmentSheetLayer, cells: Rect<number>, image: HTMLImageElement): boolean {
  return layer.image === image && isSameRect(layer.cells, cells);
}
