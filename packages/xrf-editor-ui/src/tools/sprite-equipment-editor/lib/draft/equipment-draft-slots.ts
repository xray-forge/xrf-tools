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

/**
 * Status of a new sheet's slot, which the editor groups and colours slots by.
 */
export enum EEquipmentDraftStatus {
  /** The chosen item could not be drawn, so the slot keeps the old picture. */
  FAILED = "failed",
  /** The items look different and most share no look, so the slot keeps the old picture. */
  DISPUTED = "disputed",
  /** One item is shown, and others in the slot look different from it. */
  MIXED = "mixed",
  /** The item the user picked is shown. */
  PICKED = "picked",
  /** No item has a model or a picture of its own, so the slot keeps the old picture. */
  UNPICTURED = "unpictured",
  /** An item is shown, drawn from its model. */
  MODEL = "model",
  /** An item is shown by a picture it already has. */
  PICTURE = "picture",
}

/**
 * Label and priority of a status.
 */
interface IEquipmentDraftStatusEntry {
  status: EEquipmentDraftStatus;
  label: string;
  /** Whether slots of this status should be checked before the sheet is used. */
  isNoteworthy: boolean;
}

/**
 * Every status in display order, those to check first.
 */
const EQUIPMENT_DRAFT_STATUSES: ReadonlyArray<IEquipmentDraftStatusEntry> = [
  { isNoteworthy: true, label: "Failed", status: EEquipmentDraftStatus.FAILED },
  { isNoteworthy: true, label: "Kept: items look different", status: EEquipmentDraftStatus.DISPUTED },
  { isNoteworthy: true, label: "Shared by different items", status: EEquipmentDraftStatus.MIXED },
  { isNoteworthy: false, label: "Picked", status: EEquipmentDraftStatus.PICKED },
  { isNoteworthy: false, label: "Kept: no model", status: EEquipmentDraftStatus.UNPICTURED },
  { isNoteworthy: false, label: "Drawn from models", status: EEquipmentDraftStatus.MODEL },
  { isNoteworthy: false, label: "Own pictures", status: EEquipmentDraftStatus.PICTURE },
];

/**
 * Slot of a new sheet.
 */
export interface IEquipmentDraftSlot {
  id: string;
  /** Item the slot shows or failed to show, otherwise its first item. */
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

/**
 * Groups of the slot list that start unfolded: those to check.
 */
export const NOTEWORTHY_EQUIPMENT_DRAFT_GROUPS: ReadonlyArray<string> = EQUIPMENT_DRAFT_STATUSES.filter(
  (it: IEquipmentDraftStatusEntry) => it.isNoteworthy
).map((it: IEquipmentDraftStatusEntry) => toStatusId(it.status));

/**
 * Converts the entries of a new sheet to slots.
 *
 * @param entries - Every entry of the sheet, as the backend reports it.
 * @returns The slots, in the same order.
 */
export function toEquipmentDraftSlots(entries: ReadonlyArray<EquipmentDraftEntry>): Array<IEquipmentDraftSlot> {
  return entries.map(({ picture }: EquipmentDraftEntry) => {
    const { height, width, x, y } = picture.cells;

    return { id: `${x}:${y}:${width}x${height}`, picture, section: toSection(picture), status: toStatus(picture) };
  });
}

/**
 * Groups slots by status, without empty groups.
 *
 * @param slots - Slots of a new sheet.
 * @returns The groups, those to check first.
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
 * Returns the id of the group that lists a slot.
 *
 * @param slot - Slot of a new sheet.
 * @returns Id of its node in the tree.
 */
export function toEquipmentDraftGroup(slot: IEquipmentDraftSlot): string {
  return toStatusId(slot.status);
}

/**
 * Finds the topmost slot that covers a cell.
 *
 * @param slots - Slots of a new sheet, from the lowest to the topmost.
 * @param cell - Cell as `[row, column]`.
 * @returns The slot, or null when none covers the cell.
 */
export function findEquipmentDraftSlot(
  slots: ReadonlyArray<IEquipmentDraftSlot>,
  cell: TEquipmentCell
): Nullable<IEquipmentDraftSlot> {
  return slots.filter((slot: IEquipmentDraftSlot) => isCellInRect(slot.picture.cells, cell)).at(-1) ?? null;
}

/**
 * Explains why a slot shows its picture.
 *
 * @param slot - Slot of a new sheet.
 * @returns One or more sentences.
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
