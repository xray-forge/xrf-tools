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

/** What the files say of the open sheet's items: the sheet as it was read, and each item read since, by section. */
export interface IEquipmentSource {
  sheet: SessionSnapshot<EquipmentSpriteMetadata>;
  /** Where each item of the sheet lies as its configs lay it, by section. */
  places: ReadonlyMap<string, Rect<number>>;
  items: ReadonlyMap<string, ItemIconSettings>;
  /** Why the configs of an item asked for could not be read the last time it was, by section. */
  failures: ReadonlyMap<string, string>;
}

/** Where items lie, by section; none for an item no longer on the sheet. */
export type TEquipmentPlaces = Record<string, Nullable<Rect<number>>>;

/** Whether a person picked an item to be shown in the slot it shares, by section. */
export type TEquipmentPicks = Record<string, boolean>;

/** A new sheet made from the items, whose pictures a save writes in place of the file's. */
export interface IEquipmentMadeSheet {
  /** Pixels a cell of it has. */
  density: number;
}

/** Where the sheet's pictures come from: the new sheet made, or the file's own while it is none. */
export interface IEquipmentSheetPictures {
  made: Nullable<IEquipmentMadeSheet>;
}

/** The sheet's grid as a person sizes it. */
export interface IEquipmentSheetGrid {
  /** Its whole cells. */
  size: EquipmentSheetSize;
}

/** A picture pasted over the slot an item lies in, held by the backend, which a save paints wherever the item lies. */
export interface IEquipmentPaste {
  pictureId: SessionId;
}

/** Pictures pasted over items' slots, by section; none for an item showing what the sheet gives it. */
export type TEquipmentPastes = Record<string, Nullable<IEquipmentPaste>>;

/** Items of a slot laid in other cells together, and which they are. */
export interface IEquipmentSlotPlace extends IEquipmentSlotMove {
  sections: ReadonlyArray<string>;
}

/** What a read of items says over what the files said. */
type TEquipmentItemsTaken = Pick<IEquipmentSource, "items" | "failures">;

/** How items are drawn, by section. */
export type TEquipmentRenders = Record<string, IconRenderConfig>;

/** Items to read of a sheet. */
interface IEquipmentItemsDemand {
  sheet: SessionSnapshot<EquipmentSpriteMetadata>;
  sections: ReadonlyArray<string>;
}

/**
 * What the files say of the open sheet and the edits over it: how each item is drawn, where each item lies, which item
 * a shared slot of a new sheet shows, which pictures are pasted over slots, how many cells the sheet has, and whether
 * its pictures come from a new sheet made. An item is read as a person first looks at it, and every item read is read
 * again with the sheet; only items read are drawn otherwise. An item that follows how another is drawn is drawn as that
 * one is changed, as the configs will say once it is saved. It knows nothing of how it is saved or shown.
 */
@Injectable()
export class EquipmentDocumentService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Saved while the sheet is open, as read or read again: the save refuses an item whose configs moved since they were
   * read, so it never waits for the sheet's items to be read again.
   */
  public readonly document: EditedDocument<IEquipmentSource> = new EditedDocument(this.log);

  /** How each item read is drawn by its own section's word: as its configs say, or as changed and not saved. */
  public readonly renders: IEditedPart<TEquipmentRenders> = this.document.part<TEquipmentRenders>({
    read: (source: IEquipmentSource, section: string) => this.require(source, section).configured,
  });

  /** Where each item of the sheet lies by its own section's word; a slot's items move together, or some leave it. */
  public readonly places: IEditedPart<TEquipmentPlaces> = this.document.part<TEquipmentPlaces>({
    read: (source: IEquipmentSource, section: string) => source.places.get(section) ?? null,
  });

  /**
   * Which item each shared slot of a new sheet shows, by the item's word, so a pick goes wherever the item is laid; one
   * a slot at most. No config holds one: a save writes it only in the new sheet's pixels, and none is picked as read.
   */
  public readonly picks: IEditedPart<TEquipmentPicks> = this.document.part<TEquipmentPicks>({
    read: () => false,
  });

  /** Where the sheet's pictures come from; the file's own as read. */
  public readonly pictures: IEditedPart<IEquipmentSheetPictures> = this.document.part<IEquipmentSheetPictures>({
    read: () => null,
  });

  /** Pictures pasted over items' slots, by the item's word, so one goes wherever its item is laid; none as read. */
  public readonly pastes: IEditedPart<TEquipmentPastes> = this.document.part<TEquipmentPastes>({
    read: () => null,
  });

  /** How many cells the sheet has; the file's own as read, so an undo past a save sizes it back. */
  public readonly grid: IEditedPart<IEquipmentSheetGrid> = this.document.part<IEquipmentSheetGrid>({
    read: (source: IEquipmentSource) => source.sheet.value.size,
  });

  /** The last read of items. */
  public readonly reading: CommandOperation<EquipmentItemsRead> = new CommandOperation(this.log);

  /** The item a person looks at, read as long as they do. */
  @Observable()
  private looked: Nullable<string> = null;

  private followed: Array<() => void> = [];

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService)
  ) {}

  /** Whether how items are drawn can be changed: they are read from configs a save can write into. */
  @Computed()
  public get canEdit(): boolean {
    const sheet: Nullable<EquipmentSpriteMetadata> = this.editorService.sprite.value;

    return Boolean(sheet?.canCompose && !sheet.open.isDltx);
  }

  /** The new sheet made whose pictures a save writes, or null for the file's own. */
  @Computed()
  public get made(): Nullable<IEquipmentMadeSheet> {
    return this.document.source ? this.pictures.get("made") : null;
  }

  /** The sheet's whole cells as sized here, or null for its own. */
  @Computed()
  public get size(): Nullable<EquipmentSheetSize> {
    return this.grid.changes.size ?? null;
  }

  /** Every item of the sheet, lying where it is placed here. */
  @Computed()
  public get sprites(): ReadonlyArray<EquipmentSprite> {
    const sprites: ReadonlyArray<EquipmentSprite> = this.document.source?.sheet.value.sprites ?? [];
    const { changes } = this.places;

    return sprites.map((sprite: EquipmentSprite) => {
      const place: Maybe<Nullable<Rect<number>>> = changes[sprite.section];

      return place ? { ...sprite, cells: place } : sprite;
    });
  }

  /** Items laid elsewhere than their configs lay them, those of a slot going to the same cells together. */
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

  /** Where items are laid, which each shared slot shows and the sheet's cells, as a new sheet is drawn by them. */
  @Computed()
  public get edits(): EquipmentSlotEdits {
    const source: Nullable<IEquipmentSource> = this.document.source;

    return {
      picks: Object.keys(this.picks.changes),
      places: source ? this.toPlaceChanges(source) : [],
      size: this.size,
    };
  }

  /** How every item read is drawn here, by section. */
  @Computed()
  public get looks(): ReadonlyMap<string, IconRenderConfig> {
    const items: Array<string> = [...(this.document.source?.items.keys() ?? [])];
    const { changes } = this.renders;

    return new Map(items.map((section: string) => [section, this.resolve(section, changes) as IconRenderConfig]));
  }

  /** Items read for a sheet read before, and the one looked at where it is not read; null while nothing is to read. */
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
   * @param section - The item a person looks at from now on, or null for none.
   */
  @BoundAction()
  public look(section: Nullable<string>): void {
    this.looked = section;
  }

  /**
   * @param section - An item.
   * @returns How it is drawn here, or null until it is read.
   */
  public getRender(section: string): Nullable<IconRenderConfig> {
    return this.resolve(section, this.renders.changes);
  }

  /**
   * The one rule of how an item is drawn: as its own section is changed, else as the first it follows is, else as its
   * configs say. Its twin is the backend's `ItemRenders::with_unsaved`, which draws by it from the same renders; the
   * two are tested on the same cases.
   *
   * @param section - An item.
   * @param unsaved - How items are changed and not saved, by section.
   * @returns How it is drawn with them, or null until it is read.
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
   * @param section - An item.
   * @returns Why its configs could not be read the last time it was asked for, or null.
   */
  public findFailure(section: string): Nullable<string> {
    return this.document.source?.failures.get(section) ?? null;
  }

  /** Follows the sheet: another opening of the same one is the same subject read again, any other a new one. */
  @BoundAction()
  private follow(sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>>): void {
    const source: Nullable<IEquipmentSource> = this.document.source;

    if (!sheet) {
      this.document.close();
    } else if (!source || !comparer.structural(source.sheet.value.open, sheet.value.open)) {
      this.document.open(this.toSource(sheet, { failures: new Map(), items: new Map() }));
    }
  }

  /** Reads what is asked of the sheet, and takes it as the files' word on those items; the latest ask wins. */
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

  /** Takes items read of a sheet as what the files say. */
  @BoundAction()
  private take(sheet: SessionSnapshot<EquipmentSpriteMetadata>, read: EquipmentItemsRead): void {
    const source: Nullable<IEquipmentSource> = this.document.source;

    if (source) {
      this.document.rebase(this.toRead(sheet, source, read));
    }
  }

  /**
   * @param source - What the files said as the save began.
   * @returns How every item changed is drawn, with how it was read.
   */
  public listRenderChanges(source: IEquipmentSource): Array<ItemRenderChange> {
    return Object.entries(this.renders.changes).map(([section, render]: [string, Maybe<IconRenderConfig>]) => ({
      read: this.require(source, section).configured,
      render: render as IconRenderConfig,
      section,
    }));
  }

  /**
   * @param source - What the files said as the save began.
   * @returns The edits a save writes: every item laid elsewhere, with its cells as read, and the sheet's cells.
   */
  public listSavedEdits(source: IEquipmentSource): EquipmentSlotEdits {
    return { ...this.edits, places: this.listPlaceChanges(source) };
  }

  /**
   * @returns Every picture pasted over an item's slot, of items on the sheet, in the sheet's order.
   */
  public listSavedPastes(): Array<EquipmentItemPaste> {
    const { changes } = this.pastes;

    return this.sprites.flatMap(({ section }: EquipmentSprite) => {
      const paste: Maybe<Nullable<IEquipmentPaste>> = changes[section];

      return paste ? [{ pictureId: paste.pictureId, section }] : [];
    });
  }

  /**
   * @param source - What the files said as the save began.
   * @returns Every item laid elsewhere, with its cells as read.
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
   * @param source - What the files say.
   * @returns Every item laid elsewhere that still lies on the sheet, with its cells as read.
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
   * @param sheet - The sheet as read since.
   * @param source - What the files said.
   * @param read - Items read since.
   * @returns What the files say now of the sheet and of every item read, those read since in place of the same before.
   */
  public toRead(
    sheet: SessionSnapshot<EquipmentSpriteMetadata>,
    source: IEquipmentSource,
    read: EquipmentItemsRead
  ): IEquipmentSource {
    return this.toSource(sheet, this.merge(source, read));
  }

  /**
   * @param sheet - The sheet as read.
   * @param taken - Its items read.
   * @returns What the files say of both.
   */
  private toSource(sheet: SessionSnapshot<EquipmentSpriteMetadata>, taken: TEquipmentItemsTaken): IEquipmentSource {
    return {
      ...taken,
      places: new Map(sheet.value.sprites.map((sprite: EquipmentSprite) => [sprite.section, sprite.cells] as const)),
      sheet,
    };
  }

  /**
   * @param source - What the files said.
   * @param read - Items read since.
   * @returns Its items and failures, those read in place of the same read before.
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
