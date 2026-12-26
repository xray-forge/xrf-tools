import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction, RefObservable } from "@wirestate/mobx";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import { Session, SessionScopeService } from "@xrf/ipc/session";
import {
  EquipmentSheetDrafting,
  EquipmentSheetDraftMetadata,
  EquipmentSpriteMetadata,
  SPRITE_EQUIPMENT_JOB_COMPOSE,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { ICON_DENSITIES, IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { ItemPlaceChange } from "@xrf/ipc/types/xrf-item";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EquipmentSlotEdits, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { restIconEdit } from "@/core/icons/lib/icon-settings";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { describeEquipmentSheet, IEquipmentSheetPicture } from "@/core/sprite-equipment/lib";
import { describeComposeOutcome } from "@/tools/sprite-equipment-editor/lib/draft";
import {
  EquipmentDocumentService,
  IEquipmentMadeSheet,
  TEquipmentRenders,
} from "@/tools/sprite-equipment-editor/services/equipment-document";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDraftImages } from "./equipment-draft-images";

/**
 * New sheet with the session that holds it, and the edits it was drawn with.
 */
interface IHeldEquipmentDraft {
  sessionId: SessionId;
  metadata: EquipmentSheetDraftMetadata;
  /** Render settings each read item was drawn with, by section. */
  looks: ReadonlyMap<string, IconRenderConfig>;
  /** Unsaved render settings it was drawn with, which tell how an item read only later was drawn. */
  unsaved: Readonly<Partial<TEquipmentRenders>>;
  /** Reasons items could not be redrawn, by section; each is tried again when it next changes. */
  failures: ReadonlyMap<string, string>;
  /** Slot edits of the last drawing, also of a failed one, which is tried again when they change. */
  edits: EquipmentSlotEdits;
}

/**
 * Differences between the new sheet and the document: the items to redraw, and the slot edits to apply.
 */
interface IEquipmentDraftOutdated {
  sections: ReadonlyArray<string>;
  edits: EquipmentSlotEdits;
}

/**
 * Render settings of the document when a drawing was requested.
 */
interface IEquipmentDraftLooks {
  looks: ReadonlyMap<string, IconRenderConfig>;
  unsaved: Readonly<Partial<TEquipmentRenders>>;
}

/**
 * Service that makes a new sheet from the open one's items and redraws it as the document changes.
 *
 * Making a sheet is a step of the document, and its Save writes the pictures. Undoing the step shows the file's own
 * pictures again, while the last sheet made is kept for a redo. A sheet the document needs but that is no longer kept
 * is made again without a step. A cancelled or failed run changes nothing.
 *
 * While the new sheet is shown, the slots affected by an edit are redrawn.
 */
@Injectable()
export class EquipmentDraftService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly session: Session = new Session(spriteEquipmentCommands.closeDraft, inject(SessionScopeService));

  /** Last run that made a sheet. */
  public readonly compose: JobOperation<EquipmentSheetDrafting> = new JobOperation(this.log, {
    kinds: [SPRITE_EQUIPMENT_JOB_COMPOSE],
    adopted: (drafting: Nullable<EquipmentSheetDrafting>) => {
      this.session.adopt(drafting);
      this.hold(drafting);
    },
  });

  /** Picture of the new sheet; the previous one stays until every image of the next is decoded. */
  public readonly picture: CommandOperation<IEquipmentSheetPicture> = new CommandOperation(this.log);

  /** Last redraw of items on the new sheet. */
  public readonly redrawing: CommandOperation<IHeldEquipmentDraft> = new CommandOperation(this.log);

  /** Pixels per cell the user chose, or null for the open sheet's. */
  @Observable()
  private chosenDensity: Nullable<number> = null;

  /** Last sheet made, kept while the next is made and while the file's own pictures are shown. */
  @RefObservable()
  private held: Nullable<IHeldEquipmentDraft> = null;

  private followed: Array<() => void> = [];
  private readonly images: EquipmentDraftImages;

  public constructor(
    assetService: AssetService = inject(AssetService),
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService)
  ) {
    this.images = new EquipmentDraftImages(assetService);
  }

  /**
   * Pixels per cell of the next sheet to make.
   */
  @Computed()
  public get density(): number {
    return this.chosenDensity ?? this.editorService.cellSize;
  }

  /**
   * Densities to choose from, ascending, including the open sheet's.
   */
  @Computed()
  public get densities(): Array<number> {
    return [...new Set([...ICON_DENSITIES, this.editorService.cellSize])].sort(
      (first: number, second: number) => first - second
    );
  }

  /**
   * New sheet the document takes its pictures from, or null while it uses the file's own or the sheet is not made yet.
   */
  @Computed()
  public get draft(): Nullable<EquipmentSheetDraftMetadata> {
    const draft: Nullable<EquipmentSheetDraftMetadata> = this.held?.metadata ?? null;
    const made: Nullable<IEquipmentMadeSheet> = this.documentService.made;

    return draft && made?.density === draft.density && draft.sheetId === this.editorService.sprite.snapshot?.sessionId
      ? draft
      : null;
  }

  /**
   * Session of that new sheet, or null.
   */
  @Computed()
  public get draftId(): Nullable<SessionId> {
    return this.draft && (this.held?.sessionId ?? null);
  }

  /**
   * Whether a sheet is being made or redrawn or the document is being saved, so the new sheet cannot be discarded or
   * remade.
   */
  @Computed()
  public get isBusy(): boolean {
    return this.isRedrawHeld || this.redrawing.isLoading;
  }

  /**
   * Whether the new sheet is drawn with every edit of the document, so it can be saved.
   */
  @Computed()
  public get isReady(): boolean {
    return this.draft !== null && !this.isBusy && !this.isOutdated;
  }

  /**
   * Every item of the open sheet, at the cells the new sheet draws it in.
   */
  @Computed()
  public get laid(): ReadonlyArray<EquipmentSprite> {
    const sprites: ReadonlyArray<EquipmentSprite> = this.editorService.sprite.value?.sprites ?? [];
    const places: ReadonlyArray<ItemPlaceChange> = this.draft?.edits.places ?? [];

    return sprites.map((sprite: EquipmentSprite) => {
      const place: Maybe<ItemPlaceChange> = places.find((it: ItemPlaceChange) => it.section === sprite.section);

      return place ? { ...sprite, cells: place.place } : sprite;
    });
  }

  /**
   * Whether redrawing has to wait: a sheet is being made or the document saved.
   */
  @Computed()
  private get isRedrawHeld(): boolean {
    return this.compose.isRunning || this.documentService.document.isSaving;
  }

  /**
   * Density of the new sheet the document needs but that is not kept, or null when none is missing.
   */
  @Computed()
  private get missing(): Nullable<number> {
    const made: Nullable<IEquipmentMadeSheet> = this.documentService.made;

    return made && !this.draft && !this.isRedrawHeld && this.editorService.sprite.value?.canCompose
      ? made.density
      : null;
  }

  /**
   * Sections of the read items whose render settings differ from those the new sheet was drawn with.
   */
  @Computed()
  private get outdated(): Array<string> {
    const { held } = this;

    if (!held) {
      return [];
    }

    return [...this.documentService.looks]
      .filter(
        ([section, look]: [string, IconRenderConfig]) =>
          !comparer.structural(held.looks.get(section) ?? this.documentService.resolve(section, held.unsaved), look)
      )
      .map(([section]: [string, IconRenderConfig]) => section);
  }

  /**
   * Whether the kept sheet differs from the document in render settings or slot edits.
   */
  @Computed()
  private get isOutdated(): boolean {
    return (
      this.outdated.length > 0 ||
      (this.held !== null && !comparer.structural(this.held.edits, this.documentService.edits))
    );
  }

  /**
   * Whether the kept sheet was made for another sheet, or for an earlier read of the open one.
   */
  @Computed()
  private get isLeftBehind(): boolean {
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;

    return Boolean(this.held && sheet && this.held.metadata.sheetId !== sheet.sessionId);
  }

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => this.draftId, this.decode, { fireImmediately: true }),
      reaction(
        () =>
          this.isRedrawHeld || !this.isOutdated ? null : { edits: this.documentService.edits, sections: this.outdated },
        (outdated: Nullable<IEquipmentDraftOutdated>) => {
          if (outdated) {
            void this.redrawOutdated();
          }
        },
        { equals: comparer.structural }
      ),
      reaction(
        () => this.isLeftBehind,
        (isLeftBehind: boolean) => {
          if (isLeftBehind) {
            this.release();
          }
        }
      ),
      reaction(
        () => this.missing,
        (density: Nullable<number>) => {
          if (density !== null) {
            void this.restore(density);
          }
        },
        { fireImmediately: true }
      ),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
    this.images.retain(null);
    this.release();
  }

  /**
   * Sets the density of the next sheet to make.
   *
   * @param density - Pixels per cell.
   */
  @BoundAction()
  public setDensity(density: number): void {
    this.chosenDensity = density === this.editorService.cellSize ? null : density;
  }

  /**
   * Returns why an item could not be redrawn on the new sheet after its last change.
   *
   * @param section - Section of the item.
   * @returns The reason, or null when it did not fail.
   */
  public findFailure(section: string): Nullable<string> {
    return this.held?.failures.get(section) ?? null;
  }

  /**
   * Returns to the file's own pictures as a step, keeping the new sheet for a redo.
   */
  @BoundAction()
  public discard(): void {
    this.documentService.document.step("Discard new sheet", () => this.documentService.pictures.revert(["made"]));
  }

  /**
   * Releases the kept sheet.
   */
  @BoundAction()
  private release(): void {
    this.session.release();
    this.compose.reset();
    this.held = null;
  }

  /**
   * Replaces the kept sheet with the result of a run; a run without a sheet changes nothing.
   *
   * @param drafting - Result of the run, or null when it failed.
   * @param drawn - Settings the items were drawn with. A run adopted after a reload was made before any edit, so it has
   *   none.
   * @returns Whether the run made a sheet.
   */
  @BoundAction()
  private hold(
    drafting: Nullable<EquipmentSheetDrafting>,
    drawn: IEquipmentDraftLooks = { looks: new Map(), unsaved: {} }
  ): boolean {
    if (!drafting?.sessionId || !drafting.draft) {
      return false;
    }

    this.held = {
      ...drawn,
      edits: drafting.draft.edits,
      failures: new Map(),
      metadata: drafting.draft,
      sessionId: drafting.sessionId,
    };

    return true;
  }

  /**
   * Makes a new sheet, then takes its pictures as a step.
   */
  @LeadingFlow("compose")
  public *make(): TFlow {
    const { density } = this;

    if (this.isBusy || !(yield* this.draw(density))) {
      return;
    }

    this.documentService.document.step("Make new sheet", () =>
      this.documentService.pictures.change({ made: { density } })
    );
  }

  /**
   * Makes the sheet the document needs again, without a step, because the document already has one for it.
   *
   * @param density - Pixels per cell.
   */
  @LeadingFlow("compose")
  private *restore(density: number): TFlow {
    yield* this.draw(density);
  }

  /**
   * Makes a new sheet and keeps it in place of the last one.
   *
   * @param density - Pixels per cell.
   * @returns Whether it was made.
   */
  private *draw(density: number): TFlow<boolean> {
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;

    if (!sheet?.value.canCompose) {
      return false;
    }

    const label: string = describeEquipmentSheet(sheet.value.open.sheet);
    const drawn: IEquipmentDraftLooks = this.takeLooks();

    this.log.info("Making an equipment sheet:", label, density);

    const completion: Nullable<TCommandCompletion<EquipmentSheetDrafting>> = yield* this.compose.run({
      describe: (outcome: IJobOutcome<EquipmentSheetDrafting>): IJobNotice => describeComposeOutcome(label, outcome),
      invoke: (id: string, progress) =>
        this.session.open((sessionId: SessionId) =>
          spriteEquipmentCommands.composeSprite(
            {
              density,
              edits: this.documentService.edits,
              sessionId,
              sheetId: sheet.sessionId,
              unsaved: drawn.unsaved as TEquipmentRenders,
            },
            id,
            progress
          )
        ),
      kind: SPRITE_EQUIPMENT_JOB_COMPOSE,
    });

    return this.hold(completion?.result ?? null, drawn);
  }

  /**
   * Redraws the changed items and applies the slot edits on the new sheet, once editing pauses.
   *
   * It repeats until the sheet matches the document, so changes made meanwhile are drawn next and intermediate values
   * of a slider are skipped. After a failed call, each item is tried again when it next changes, and the slot edits
   * when they do.
   */
  @LeadingFlow()
  private *redrawOutdated(): TFlow {
    while (this.draftId && !this.isRedrawHeld && this.isOutdated) {
      const drawn: IEquipmentDraftLooks = this.takeLooks();

      yield* call(restIconEdit());

      const { draftId, held, outdated: sections } = this;
      const { edits } = this.documentService;

      if (!draftId || !held || this.isRedrawHeld || !comparer.structural(drawn, this.takeLooks())) {
        continue;
      }

      const looks: ReadonlyMap<string, IconRenderConfig> = new Map([
        ...held.looks,
        ...sections.map((section: string) => [section, drawn.looks.get(section) as IconRenderConfig] as const),
      ]);
      const failures: Map<string, string> = new Map(held.failures);

      sections.forEach((section: string) => failures.delete(section));

      const completion: TCommandCompletion<IHeldEquipmentDraft> = yield* this.redrawing.run({
        command: () =>
          this.session.open(async (sessionId: SessionId) => {
            const metadata: EquipmentSheetDraftMetadata = await spriteEquipmentCommands.redrawDraft({
              draftId,
              edits,
              sections,
              sessionId,
              unsaved: drawn.unsaved as TEquipmentRenders,
            });

            return { edits, failures, looks, metadata, sessionId, unsaved: drawn.unsaved };
          }),
        failure: "Could not draw the items on the new sheet again",
        name: "Redraw equipment sheet items",
        subject: sections.length > 0 ? sections.join(", ") : "Slots of the new sheet",
      });

      const { error } = completion;

      this.held =
        error === null
          ? completion.result
          : {
              ...held,
              edits,
              failures: new Map([...failures, ...sections.map((it: string) => [it, error.message] as const)]),
              looks,
            };
    }
  }

  /**
   * Returns the document's current render settings.
   */
  private takeLooks(): IEquipmentDraftLooks {
    return { looks: this.documentService.looks, unsaved: { ...this.documentService.renders.changes } };
  }

  /**
   * Decodes the shown new sheet, then releases the images only other sheets used.
   *
   * @param draftId - Session of the new sheet, or null to release every image.
   */
  @LatestFlow()
  private *decode(draftId: Nullable<SessionId>): TFlow {
    const { draft } = this;

    if (!draftId || !draft) {
      this.picture.reset();
      this.images.retain(null);

      return;
    }

    const completion: TCommandCompletion<IEquipmentSheetPicture> = yield* this.picture.run({
      command: () => this.images.read(draftId, draft),
      failure: "Could not decode the new sheet",
      name: "Decode new equipment sheet",
      subject: draftId,
    });

    if (completion.error === null) {
      this.images.retain(draft);
    }
  }
}
