import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { LatestFlow, TFlow } from "@xrf/flow";
import { formatCount } from "@xrf/format";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import {
  EquipmentItemFailure,
  EquipmentItemsRead,
  EquipmentItemsSaved,
  EquipmentSpriteMetadata,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig, ItemIconSettings, ItemRenderChange } from "@xrf/ipc/types/xrf-icon-renderer";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { EditedDocument, IEditedPart } from "@/core/editing";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/** What the files say of the open sheet's items: the sheet as it was read, and each item read since, by section. */
export interface IEquipmentSource {
  sheet: SessionSnapshot<EquipmentSpriteMetadata>;
  items: ReadonlyMap<string, ItemIconSettings>;
  /** Why the configs of an item asked for could not be read the last time it was, by section. */
  failures: ReadonlyMap<string, string>;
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
 * What the tool's one Save writes, over the items of the open sheet: how each is drawn. An item is read as a person
 * first looks at it, and every item read is read again with the sheet; only items read are edited. An item that
 * follows how another is drawn is drawn as that one is changed, as the configs will say once it is saved.
 */
@Injectable()
export class EquipmentDocumentService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Saved while the sheet is open, as read or read again: the save refuses an item whose configs moved since they were
   * read, so it never waits for the sheet's items to be read again.
   */
  public readonly document: EditedDocument<IEquipmentSource> = new EditedDocument(this.log, {
    canWrite: (source: IEquipmentSource) =>
      this.editorService.sprite.snapshot !== null && !source.sheet.value.open.isDltx,
    write: (source: IEquipmentSource) => this.write(source),
  });

  /** How each item read is drawn by its own section's word: as its configs say, or as changed and not saved. */
  public readonly renders: IEditedPart<TEquipmentRenders> = this.document.part<TEquipmentRenders>({
    read: (source: IEquipmentSource, section: string) => this.require(source, section).configured,
    reveal: ([section]: ReadonlyArray<string>) => {
      if (section !== undefined) {
        this.gridService.revealItem(section);
      }
    },
  });

  /** The last read of items. */
  public readonly reading: CommandOperation<EquipmentItemsRead> = new CommandOperation(this.log);

  /** The last save. */
  public readonly saving: CommandOperation<EquipmentItemsSaved> = new CommandOperation(this.log);

  /** The item a person looks at, read as long as they do. */
  @Observable()
  private looked: Nullable<string> = null;

  private followed: Array<() => void> = [];

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService)
  ) {}

  /** Whether how items are drawn can be changed: they are read from configs a save can write into. */
  @Computed()
  public get canEdit(): boolean {
    const sheet: Nullable<EquipmentSpriteMetadata> = this.editorService.sprite.value;

    return Boolean(sheet?.canCompose && !sheet.open.isDltx);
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
      this.document.open({ failures: new Map(), items: new Map(), sheet });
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
      this.document.rebase({ ...this.merge(source, read), sheet });
    }
  }

  /**
   * Writes how every changed item is drawn, all or none, and takes every item read as the files say once written, as
   * those following one of them changed too.
   */
  private *write(source: IEquipmentSource): TFlow<Nullable<IEquipmentSource>> {
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;

    if (!sheet) {
      return null;
    }

    const renders: Array<ItemRenderChange> = Object.entries(this.renders.changes).map(
      ([section, render]: [string, Maybe<IconRenderConfig>]) => ({
        read: this.require(source, section).configured,
        render: render as IconRenderConfig,
        section,
      })
    );
    const completion: TCommandCompletion<EquipmentItemsSaved> = yield* this.saving.run({
      command: () => spriteEquipmentCommands.saveItems(sheet.sessionId, renders, [...source.items.keys()]),
      failure: "Could not save how the items are drawn",
      name: "Save items",
      subject: renders.map((change: ItemRenderChange) => change.section).join(", "),
      success: ({ files }: EquipmentItemsSaved) => ({
        details: files.join("\n"),
        title: `Saved how ${formatCount(renders.length)} ${renders.length === 1 ? "item is" : "items are"} drawn`,
      }),
    });

    if (completion.error !== null) {
      return null;
    }

    // The sheet as it stands once the files moved, so its items are not read again for the commit.
    return { ...this.merge(source, completion.result.read), sheet: this.editorService.sprite.snapshot ?? sheet };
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
