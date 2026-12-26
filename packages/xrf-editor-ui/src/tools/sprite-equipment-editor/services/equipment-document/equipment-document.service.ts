import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { LatestFlow, TFlow } from "@xrf/flow";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import {
  EquipmentItemFailure,
  EquipmentItemPaste,
  EquipmentItemsRead,
  EquipmentSpriteMetadata,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig, ItemIconSettings, ItemRenderChange } from "@xrf/ipc/types/xrf-icon-renderer";
import { ItemPlaceChange } from "@xrf/ipc/types/xrf-item";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EquipmentSheetSize, EquipmentSlotEdits, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { EditedDocument, IEditedPart } from "@/core/editing";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { IEquipmentSlotMove, isSameRect } from "@/core/sprite-equipment/lib";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Content of the open sheet's files: the sheet as read, and the items read so far, by section.
 */
export interface IEquipmentSource {
  sheet: SessionSnapshot<EquipmentSpriteMetadata>;
  /** Cells of every item on the sheet as its configs place it, by section. */
  places: ReadonlyMap<string, Rect<number>>;
  items: ReadonlyMap<string, ItemIconSettings>;
  /** Reasons the last read of an item failed, by section. */
  failures: ReadonlyMap<string, string>;
}

/**
 * Cells of items by section, or null for an item no longer on the sheet.
 */
export type TEquipmentPlaces = Record<string, Nullable<Rect<number>>>;

/**
 * Whether the user picked an item to be shown in its shared slot, by section.
 */
export type TEquipmentPicks = Record<string, boolean>;

/**
 * New sheet made from the items, whose pictures a save writes instead of the file's.
 */
export interface IEquipmentMadeSheet {
  /** Pixels per cell. */
  density: number;
}

/**
 * Source of the sheet's pictures: a new sheet, or null for the file's own.
 */
export interface IEquipmentSheetPictures {
  made: Nullable<IEquipmentMadeSheet>;
}

/**
 * Editable grid of the sheet.
 */
export interface IEquipmentSheetGrid {
  /** Size in whole cells. */
  size: EquipmentSheetSize;
}

/**
 * Picture pasted over an item's slot. The backend holds it, and a save draws it wherever the item is placed.
 */
export interface IEquipmentPaste {
  pictureId: SessionId;
}

/**
 * Pasted pictures by section, or null for an item without one.
 */
export type TEquipmentPastes = Record<string, Nullable<IEquipmentPaste>>;

/**
 * Move of a slot's items to other cells, with their sections.
 */
export interface IEquipmentSlotPlace extends IEquipmentSlotMove {
  sections: ReadonlyArray<string>;
}

/**
 * Items read so far and the reads that failed.
 */
type TEquipmentItemsTaken = Pick<IEquipmentSource, "items" | "failures">;

/**
 * Render settings of items, by section.
 */
export type TEquipmentRenders = Record<string, IconRenderConfig>;

/**
 * Items to read from a sheet.
 */
interface IEquipmentItemsDemand {
  sheet: SessionSnapshot<EquipmentSpriteMetadata>;
  sections: ReadonlyArray<string>;
}

/**
 * Service that holds the open sheet's document: the content of its files and the unsaved edits over it.
 *
 * An item's configs are read when the user first looks at it and again whenever the sheet is, and only a read item's
 * drawing can be changed. An item that follows another is drawn with that one's unsaved changes, as it will be after a
 * save.
 */
@Injectable()
export class EquipmentDocumentService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Document of the sheet. It can be saved before the items are read again, because the save refuses an item whose
   * configs changed since they were read.
   */
  public readonly document: EditedDocument<IEquipmentSource> = new EditedDocument(this.log);

  /** Render settings of each read item's own section. */
  public readonly renders: IEditedPart<TEquipmentRenders> = this.document.part<TEquipmentRenders>({
    read: (source: IEquipmentSource, section: string) => this.require(source, section).configured,
  });

  /** Cells of each item on the sheet. The items of a slot move together, or some leave it. */
  public readonly places: IEditedPart<TEquipmentPlaces> = this.document.part<TEquipmentPlaces>({
    read: (source: IEquipmentSource, section: string) => source.places.get(section) ?? null,
  });

  /**
   * Items picked to be shown in shared slots of a new sheet, at most one per slot.
   *
   * A pick belongs to the item, so it moves with it. Configs do not store picks; a save only writes them as pixels of
   * the new sheet.
   */
  public readonly picks: IEditedPart<TEquipmentPicks> = this.document.part<TEquipmentPicks>({
    read: () => false,
  });

  /** Source of the sheet's pictures, the file itself by default. */
  public readonly pictures: IEditedPart<IEquipmentSheetPictures> = this.document.part<IEquipmentSheetPictures>({
    read: () => null,
  });

  /** Pictures pasted over slots. A paste belongs to the item, so it moves with it. */
  public readonly pastes: IEditedPart<TEquipmentPastes> = this.document.part<TEquipmentPastes>({
    read: () => null,
  });

  /** Size of the sheet's grid. It is compared with the file, so an undo past a save restores the old size. */
  public readonly grid: IEditedPart<IEquipmentSheetGrid> = this.document.part<IEquipmentSheetGrid>({
    read: (source: IEquipmentSource) => source.sheet.value.size,
  });

  /** Last read of items. */
  public readonly reading: CommandOperation<EquipmentItemsRead> = new CommandOperation(this.log);

  /** Item the user looks at, or null. */
  @Observable()
  private looked: Nullable<string> = null;

  private followed: Array<() => void> = [];

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService)
  ) {}

  /**
   * Whether items can be edited: their configs can be read and written, and are not patched by DLTX.
   */
  @Computed()
  public get canEdit(): boolean {
    const sheet: Nullable<EquipmentSpriteMetadata> = this.editorService.sprite.value;

    return Boolean(sheet?.canCompose && !sheet.open.isDltx);
  }

  /**
   * New sheet whose pictures a save writes, or null for the file's own.
   */
  @Computed()
  public get made(): Nullable<IEquipmentMadeSheet> {
    return this.document.source ? this.pictures.get("made") : null;
  }

  /**
   * Unsaved size of the sheet in whole cells, or null while it is unchanged.
   */
  @Computed()
  public get size(): Nullable<EquipmentSheetSize> {
    return this.grid.changes.size ?? null;
  }

  /**
   * Every item of the sheet, at its current cells.
   */
  @Computed()
  public get sprites(): ReadonlyArray<EquipmentSprite> {
    const sprites: ReadonlyArray<EquipmentSprite> = this.document.source?.sheet.value.sprites ?? [];
    const { changes } = this.places;

    return sprites.map((sprite: EquipmentSprite) => {
      const place: Maybe<Nullable<Rect<number>>> = changes[sprite.section];

      return place ? { ...sprite, cells: place } : sprite;
    });
  }

  /**
   * Unsaved moves; items that move between the same cells form one move.
   */
  @Computed()
  public get moves(): ReadonlyArray<IEquipmentSlotPlace> {
    const moves: Array<IEquipmentSlotPlace> = [];

    for (const { place: to, read: from, section } of this.edits.places) {
      const slot: Maybe<IEquipmentSlotPlace> = moves.find(
        (move: IEquipmentSlotPlace) => isSameRect(move.from, from) && isSameRect(move.to, to)
      );

      if (slot) {
        (slot.sections as Array<string>).push(section);
      } else {
        moves.push({ from, sections: [section], to });
      }
    }

    return moves;
  }

  /**
   * Unsaved picks, moves and grid size, which a new sheet is drawn with.
   */
  @Computed()
  public get edits(): EquipmentSlotEdits {
    const source: Nullable<IEquipmentSource> = this.document.source;

    return {
      picks: Object.keys(this.picks.changes),
      places: source ? this.toPlaceChanges(source) : [],
      size: this.size,
    };
  }

  /**
   * Current render settings of every read item, by section.
   */
  @Computed()
  public get looks(): ReadonlyMap<string, IconRenderConfig> {
    const items: Array<string> = [...(this.document.source?.items.keys() ?? [])];
    const { changes } = this.renders;

    return new Map(items.map((section: string) => [section, this.resolve(section, changes) as IconRenderConfig]));
  }

  /**
   * Items to read: all known ones when the sheet was read again, and the one looked at when it is not read yet. Null
   * while there is nothing to read.
   */
  @Computed()
  private get demand(): Nullable<IEquipmentItemsDemand> {
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;
    const source: Nullable<IEquipmentSource> = this.document.source;

    if (!sheet || !source || this.document.isSaving || !sheet.value.canCompose) {
      return null;
    }

    const isReread: boolean = source.sheet !== sheet;
    const sections: Set<string> = new Set(isReread ? source.items.keys() : []);

    if (this.looked && !source.items.has(this.looked)) {
      sections.add(this.looked);
    }

    return isReread || sections.size > 0 ? { sheet, sections: [...sections] } : null;
  }

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => this.editorService.sprite.snapshot, this.follow, { fireImmediately: true }),
      reaction(() => this.demand, this.read, { equals: comparer.structural, fireImmediately: true }),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
    this.document.close();
  }

  /**
   * Sets the item the user looks at, so its configs are read.
   *
   * @param section - Section of the item, or null for none.
   */
  @BoundAction()
  public look(section: Nullable<string>): void {
    this.looked = section;
  }

  /**
   * Returns the current render settings of an item.
   *
   * @param section - Section of the item.
   * @returns The settings, or null until the item is read.
   */
  public getRender(section: string): Nullable<IconRenderConfig> {
    return this.resolve(section, this.renders.changes);
  }

  /**
   * Resolves how an item is drawn: by its own unsaved change, else by that of the first item it follows that has one,
   * else by its configs.
   *
   * The backend's `ItemRenders::with_unsaved` applies the same rule, and both are tested on the same cases.
   *
   * @param section - Section of the item.
   * @param unsaved - Unsaved render settings, by section.
   * @returns The settings, or null until the item is read.
   */
  public resolve(section: string, unsaved: Readonly<Partial<TEquipmentRenders>>): Nullable<IconRenderConfig> {
    const item: Maybe<ItemIconSettings> = this.document.source?.items.get(section);

    if (!item) {
      return null;
    }

    const decides: Maybe<string> = [section, ...item.follows].find((it: string) => unsaved[it] !== undefined);

    return decides === undefined ? item.configured : (unsaved[decides] as IconRenderConfig);
  }

  /**
   * Returns why the last read of an item failed.
   *
   * @param section - Section of the item.
   * @returns The reason, or null when it did not fail.
   */
  public findFailure(section: string): Nullable<string> {
    return this.document.source?.failures.get(section) ?? null;
  }

  /**
   * Opens the document on another sheet, or closes it with the sheet. A sheet read again keeps its document.
   */
  @BoundAction()
  private follow(sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>>): void {
    const source: Nullable<IEquipmentSource> = this.document.source;

    if (!sheet) {
      this.document.close();
    } else if (!source || !comparer.structural(source.sheet.value.open, sheet.value.open)) {
      this.document.open(this.toSource(sheet, { failures: new Map(), items: new Map() }));
    }
  }

  /**
   * Reads the requested items and rebases the document on them; the latest request wins.
   */
  @LatestFlow()
  private *read(demand: Nullable<IEquipmentItemsDemand>): TFlow {
    if (!demand) {
      return;
    }

    const { sections, sheet } = demand;
    const completion: TCommandCompletion<EquipmentItemsRead> = yield* this.reading.run({
      command: async () =>
        sections.length > 0
          ? spriteEquipmentCommands.readItems(sheet.sessionId, [...sections])
          : { failures: [], items: [] },
      failure: "Could not read how the items' icons are drawn",
      name: "Read items",
      subject: sections.join(", "),
    });

    if (completion.error === null) {
      this.take(sheet, completion.result);
    }
  }

  /**
   * Rebases the document on a sheet and the items read from it.
   */
  @BoundAction()
  private take(sheet: SessionSnapshot<EquipmentSpriteMetadata>, read: EquipmentItemsRead): void {
    const source: Nullable<IEquipmentSource> = this.document.source;

    if (source) {
      this.document.rebase(this.toRead(sheet, source, read));
    }
  }

  /**
   * Lists the render changes a save writes.
   *
   * @param source - Content of the files when the save began.
   * @returns The settings of every changed item, now and as read.
   */
  public listRenderChanges(source: IEquipmentSource): Array<ItemRenderChange> {
    return Object.entries(this.renders.changes).map(([section, render]: [string, Maybe<IconRenderConfig>]) => ({
      read: this.require(source, section).configured,
      render: render as IconRenderConfig,
      section,
    }));
  }

  /**
   * Returns the slot edits a save writes.
   *
   * @param source - Content of the files when the save began.
   * @returns The picks, every moved item with its cells as read, and the sheet's size.
   */
  public listSavedEdits(source: IEquipmentSource): EquipmentSlotEdits {
    return { ...this.edits, places: this.listPlaceChanges(source) };
  }

  /**
   * Lists the pasted pictures a save writes.
   *
   * @returns The pastes of the items on the sheet, in the sheet's order.
   */
  public listSavedPastes(): Array<EquipmentItemPaste> {
    const { changes } = this.pastes;

    return this.sprites.flatMap(({ section }: EquipmentSprite) => {
      const paste: Maybe<Nullable<IEquipmentPaste>> = changes[section];

      return paste ? [{ pictureId: paste.pictureId, section }] : [];
    });
  }

  /**
   * Lists the moved items a save writes.
   *
   * @param source - Content of the files when the save began.
   * @returns The new cells of every moved item, with its cells as read.
   * @throws {XrfApplicationError} When a moved item is no longer on the sheet.
   */
  private listPlaceChanges(source: IEquipmentSource): Array<ItemPlaceChange> {
    const changes: Array<ItemPlaceChange> = this.toPlaceChanges(source);
    const lost: Maybe<string> = Object.keys(this.places.changes).find(
      (section: string) => !changes.some((change: ItemPlaceChange) => change.section === section)
    );

    if (lost !== undefined) {
      throw new XrfApplicationError(`'${lost}' no longer lies on the sheet, so it cannot be laid elsewhere.`);
    }

    return changes;
  }

  /**
   * Lists the moved items that are still on the sheet.
   *
   * @param source - Content of the files.
   * @returns The new cells of each, with its cells as read.
   */
  private toPlaceChanges(source: IEquipmentSource): Array<ItemPlaceChange> {
    return Object.entries(this.places.changes).flatMap(
      ([section, place]: [string, Maybe<Nullable<Rect<number>>>]): Array<ItemPlaceChange> => {
        const read: Maybe<Rect<number>> = source.places.get(section);

        return read && place ? [{ place, read, section }] : [];
      }
    );
  }

  /**
   * Combines the last content with a newer read of the sheet and some items.
   *
   * @param sheet - Sheet as read now.
   * @param source - Previous content of the files.
   * @param read - Items read now, which replace their earlier reads.
   * @returns The current content.
   */
  public toRead(
    sheet: SessionSnapshot<EquipmentSpriteMetadata>,
    source: IEquipmentSource,
    read: EquipmentItemsRead
  ): IEquipmentSource {
    return this.toSource(sheet, this.merge(source, read));
  }

  /**
   * Creates the document's source from a sheet and its items.
   *
   * @param sheet - Sheet as read.
   * @param taken - Items read from it.
   * @returns The source.
   */
  private toSource(sheet: SessionSnapshot<EquipmentSpriteMetadata>, taken: TEquipmentItemsTaken): IEquipmentSource {
    return {
      ...taken,
      places: new Map(sheet.value.sprites.map((sprite: EquipmentSprite) => [sprite.section, sprite.cells] as const)),
      sheet,
    };
  }

  /**
   * Merges newly read items into those read before.
   *
   * @param source - Previous content of the files.
   * @param read - Items read now, which replace their earlier reads.
   * @returns The items and failures.
   */
  private merge(source: IEquipmentSource, read: EquipmentItemsRead): TEquipmentItemsTaken {
    read.failures.forEach((failure: EquipmentItemFailure) =>
      this.log.warn("Could not read how an item is drawn:", failure.section, failure.reason)
    );

    const failures: Map<string, string> = new Map(source.failures);

    read.items.forEach((item: ItemIconSettings) => failures.delete(item.item.section));
    read.failures.forEach((failure: EquipmentItemFailure) => failures.set(failure.section, failure.reason));

    return {
      failures,
      items: new Map([
        ...source.items,
        ...read.items.map((item: ItemIconSettings) => [item.item.section, item] as const),
      ]),
    };
  }

  private require(source: IEquipmentSource, section: string): ItemIconSettings {
    const item: Maybe<ItemIconSettings> = source.items.get(section);

    if (!item) {
      throw new XrfApplicationError(`'${section}' is not read, so how it is drawn is not known.`);
    }

    return item;
  }
}
