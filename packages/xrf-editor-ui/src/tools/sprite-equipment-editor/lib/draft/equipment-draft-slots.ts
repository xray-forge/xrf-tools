import { EquipmentDraftEntry } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import {
  EquipmentSheetPicture,
  ESheetSlotContent,
  EShownPictureSource,
  ESlotKeptReason,
} from "@xrf/ipc/types/xrf-sprite";
import { assertExhaustive, Nullable } from "@xrf/types";
import { ITreeNode } from "@xrf/ui/tree";

import { isCellInRect, TEquipmentCell } from "@/core/sprite-equipment/lib";

/** What became of a slot of a new sheet, as the editor groups and colours them. */
export enum EEquipmentDraftStatus {
  /** The picture of the item it was to show could not be had. */
  FAILED = "failed",
  /** Its items look unlike each other, and none of the looks is of most. */
  DISPUTED = "disputed",
  /** It shows one of its items, and others in it look unlike that one. */
  MIXED = "mixed",
  /** It shows the one of its items a person picked. */
  PICKED = "picked",
  /** None of its items has a picture besides the sheet's. */
  UNPICTURED = "unpictured",
  /** It shows an item's model. */
  MODEL = "model",
  /** It shows a picture an item has already. */
  PICTURE = "picture",
}

/** One status as the editor names it. */
interface IEquipmentDraftStatusEntry {
  status: EEquipmentDraftStatus;
  label: string;
  /** Whether its slots are worth a look before the sheet is used. */
  isNoteworthy: boolean;
}

/** Every status, what is worth a look first. */
const EQUIPMENT_DRAFT_STATUSES: ReadonlyArray<IEquipmentDraftStatusEntry> = [
  { isNoteworthy: true, label: "Failed", status: EEquipmentDraftStatus.FAILED },
  { isNoteworthy: true, label: "Kept: items look different", status: EEquipmentDraftStatus.DISPUTED },
  { isNoteworthy: true, label: "Shared by different items", status: EEquipmentDraftStatus.MIXED },
  { isNoteworthy: false, label: "Picked", status: EEquipmentDraftStatus.PICKED },
  { isNoteworthy: false, label: "Kept: no model", status: EEquipmentDraftStatus.UNPICTURED },
  { isNoteworthy: false, label: "Drawn from models", status: EEquipmentDraftStatus.MODEL },
  { isNoteworthy: false, label: "Own pictures", status: EEquipmentDraftStatus.PICTURE },
];

/** One slot of a new sheet. */
export interface IEquipmentDraftSlot {
  id: string;
  /** The item it shows, or the first in it where it shows none. */
  section: string;
  status: EEquipmentDraftStatus;
  picture: EquipmentSheetPicture;
}

function toStatus({ content }: EquipmentSheetPicture): EEquipmentDraftStatus {
  if (content.kind === ESheetSlotContent.SHOWN) {
    if (content.isPicked) {
      return EEquipmentDraftStatus.PICKED;
    }

    if (content.unlike.length) {
      return EEquipmentDraftStatus.MIXED;
    }

    return content.source === EShownPictureSource.MODEL ? EEquipmentDraftStatus.MODEL : EEquipmentDraftStatus.PICTURE;
  }

  switch (content.reason.kind) {
    case ESlotKeptReason.FAILED:
      return EEquipmentDraftStatus.FAILED;

    case ESlotKeptReason.DISPUTED:
      return EEquipmentDraftStatus.DISPUTED;

    case ESlotKeptReason.UNPICTURED:
      return EEquipmentDraftStatus.UNPICTURED;

    default:
      return assertExhaustive(content.reason);
  }
}

function toSection({ content, sections }: EquipmentSheetPicture): string {
  if (content.kind === ESheetSlotContent.SHOWN) {
    return content.section;
  }

  return content.reason.kind === ESlotKeptReason.FAILED ? content.reason.section : sections[0];
}

function toStatusId(status: EEquipmentDraftStatus): string {
  return `status:${status}`;
}

/** The groups a list of slots starts with unfolded: those worth a look. */
export const NOTEWORTHY_EQUIPMENT_DRAFT_GROUPS: ReadonlyArray<string> = EQUIPMENT_DRAFT_STATUSES.filter(
  (it: IEquipmentDraftStatusEntry) => it.isNoteworthy
).map((it: IEquipmentDraftStatusEntry) => toStatusId(it.status));

/**
 * @param entries - Every slot of a new sheet, as the backend answered.
 * @returns The slots as the editor shows them, in the same order.
 */
export function toEquipmentDraftSlots(entries: ReadonlyArray<EquipmentDraftEntry>): Array<IEquipmentDraftSlot> {
  return entries.map(({ picture }: EquipmentDraftEntry) => {
    const { height, width, x, y } = picture.cells;

    return { id: `${x}:${y}:${width}x${height}`, picture, section: toSection(picture), status: toStatus(picture) };
  });
}

/**
 * Groups slots by what became of them, leaving out what became of none.
 *
 * @param slots - Slots of a new sheet.
 * @returns The groups, what is worth a look first.
 */
export function toEquipmentDraftTree(slots: ReadonlyArray<IEquipmentDraftSlot>): Array<ITreeNode<IEquipmentDraftSlot>> {
  return EQUIPMENT_DRAFT_STATUSES.map(
    ({ label, status }: IEquipmentDraftStatusEntry): ITreeNode<IEquipmentDraftSlot> => ({
      children: slots
        .filter((slot: IEquipmentDraftSlot) => slot.status === status)
        .map((slot: IEquipmentDraftSlot) => ({ id: slot.id, label: slot.section, payload: slot })),
      id: toStatusId(status),
      label,
    })
  ).filter((node: ITreeNode<IEquipmentDraftSlot>) => node.children?.length);
}

/**
 * @param slot - Slot to find the group of.
 * @returns The id of the group listing it.
 */
export function toEquipmentDraftGroup(slot: IEquipmentDraftSlot): string {
  return toStatusId(slot.status);
}

/**
 * @param slots - Slots of a new sheet, from the lowest to the topmost.
 * @param cell - Cell to look under.
 * @returns The slot seen in the cell, or null where none covers it.
 */
export function findEquipmentDraftSlot(
  slots: ReadonlyArray<IEquipmentDraftSlot>,
  cell: TEquipmentCell
): Nullable<IEquipmentDraftSlot> {
  return slots.filter((slot: IEquipmentDraftSlot) => isCellInRect(slot.picture.cells, cell)).at(-1) ?? null;
}

/**
 * Says in a sentence or two why a slot shows what it does.
 *
 * @param slot - Slot to explain.
 * @returns The explanation.
 */
export function describeEquipmentDraftSlot(slot: IEquipmentDraftSlot): string {
  const { content } = slot.picture;

  if (content.kind === ESheetSlotContent.SHOWN) {
    const shown: string = {
      [EShownPictureSource.FILE]: `Shows the icon file ${content.section} names.`,
      [EShownPictureSource.MODEL]: `Drawn from the model of ${content.section}.`,
      [EShownPictureSource.RENDERED]: `Shows the saved render of ${content.section}.`,
    }[content.source];

    const picked: string = content.isPicked ? `${shown} Picked among the items sharing it.` : shown;

    return content.unlike.length ? `${picked} Items of another look use it too: ${content.unlike.join(", ")}.` : picked;
  }

  const kept: string = content.isBlank ? "so it stays empty." : "so it keeps the old picture.";

  switch (content.reason.kind) {
    case ESlotKeptReason.FAILED:
      return `${content.reason.section} could not be drawn, ${kept} ${content.reason.error}`;

    case ESlotKeptReason.DISPUTED:
      return `Its items look different from each other and no look is shared by most, ${kept}`;

    case ESlotKeptReason.UNPICTURED:
      return `None of its items has a model or a picture of its own, ${kept}`;

    default:
      return assertExhaustive(content.reason);
  }
}
