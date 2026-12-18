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

/** A new sheet, the handle the backend holds it under, and how its items were drawn. */
interface IHeldEquipmentDraft {
  sessionId: SessionId;
  metadata: EquipmentSheetDraftMetadata;
  /** How each item read was drawn, by section. */
  looks: ReadonlyMap<string, IconRenderConfig>;
  /** The unsaved renders it was drawn with, which decide how an item read only since was drawn. */
  unsaved: Readonly<Partial<TEquipmentRenders>>;
  /** Why items could not be drawn again, by section; each is tried again as it next changes. */
  failures: ReadonlyMap<string, string>;
  /** Where items lie and which each shared slot shows as it was last drawn, or tried to be: tried again as they change. */
  edits: EquipmentSlotEdits;
}

/** What the new sheet held shows otherwise than the document says: the items, and where every item lies. */
interface IEquipmentDraftOutdated {
  sections: ReadonlyArray<string>;
  edits: EquipmentSlotEdits;
}

/** How items are to be drawn, as the document said when a drawing was asked for. */
interface IEquipmentDraftLooks {
  looks: ReadonlyMap<string, IconRenderConfig>;
  unsaved: Readonly<Partial<TEquipmentRenders>>;
}

/**
 * The sheet made anew from the items of the open one. Making it is a step of the document, whose Save then writes its
 * pictures; undoing that step shows the file's own again. The last one made is kept while it is not shown, so a redo
 * shows it again as it was; one the document asks for and that is not kept is made again, as no step. A run that is
 * stopped or fails leaves things as they were. Items are drawn, laid and picked as the document says, saved or not, and
 * the slots that changes drawn again while the new sheet is shown.
 */
@Injectable()
export class EquipmentDraftService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly session: Session = new Session(spriteEquipmentCommands.closeDraft, inject(SessionScopeService));

  /** The last run making a sheet. */
  public readonly compose: JobOperation<EquipmentSheetDrafting> = new JobOperation(this.log, {
    kinds: [SPRITE_EQUIPMENT_JOB_COMPOSE],
    adopted: (drafting: Nullable<EquipmentSheetDrafting>) => {
      this.session.adopt(drafting);
      this.hold(drafting);
    },
  });

  /** The new sheet's picture, the last one's until every image of the next is decoded. */
  public readonly picture: CommandOperation<IEquipmentSheetPicture> = new CommandOperation(this.log);

  /** Drawing items of the new sheet again. */
  public readonly redrawing: CommandOperation<IHeldEquipmentDraft> = new CommandOperation(this.log);

  /** Pixels a person chose a cell to have, or none for as many as on the open sheet. */
  @Observable()
  private chosenDensity: Nullable<number> = null;

  /** The last sheet made, kept while another is and while the document shows the file's own pictures. */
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

  /** Pixels a cell of the next sheet made has. */
  @Computed()
  public get density(): number {
    return this.chosenDensity ?? this.editorService.cellSize;
  }

  /** The densities offered, the open sheet's among them. */
  @Computed()
  public get densities(): Array<number> {
    return [...new Set([...ICON_DENSITIES, this.editorService.cellSize])].sort(
      (first: number, second: number) => first - second
    );
  }

  /** The new sheet the document takes its pictures from, or null while it takes the file's own or it is being made. */
  @Computed()
  public get draft(): Nullable<EquipmentSheetDraftMetadata> {
    const draft: Nullable<EquipmentSheetDraftMetadata> = this.held?.metadata ?? null;
    const made: Nullable<IEquipmentMadeSheet> = this.documentService.made;

    return draft && made?.density === draft.density && draft.sheetId === this.editorService.sprite.snapshot?.sessionId
      ? draft
      : null;
  }

  /** The handle of the new sheet shown. */
  @Computed()
  public get draftId(): Nullable<SessionId> {
    return this.draft && (this.held?.sessionId ?? null);
  }

  /** Whether the new sheet can be neither let go nor made again for now. */
  @Computed()
  public get isBusy(): boolean {
    return this.isRedrawHeld || this.redrawing.isLoading;
  }

  /** Whether the new sheet shown is drawn as the document says, so it can be written. */
  @Computed()
  public get isReady(): boolean {
    return this.draft !== null && !this.isBusy && !this.isOutdated;
  }

  /** Every item of the open sheet, where the new sheet shown lays it. */
  @Computed()
  public get laid(): ReadonlyArray<EquipmentSprite> {
    const sprites: ReadonlyArray<EquipmentSprite> = this.editorService.sprite.value?.sprites ?? [];
    const places: ReadonlyArray<ItemPlaceChange> = this.draft?.edits.places ?? [];

    return sprites.map((sprite: EquipmentSprite) => {
      const place: Maybe<ItemPlaceChange> = places.find((it: ItemPlaceChange) => it.section === sprite.section);

      return place ? { ...sprite, cells: place.place } : sprite;
    });
  }

  /** Whether items wait to be drawn again: the next sheet is being made, or the document written. */
  @Computed()
  private get isRedrawHeld(): boolean {
    return this.compose.isRunning || this.documentService.document.isSaving;
  }

  /** The density of the new sheet the document asks for and none is kept of, or null while it asks for none. */
  @Computed()
  private get missing(): Nullable<number> {
    const made: Nullable<IEquipmentMadeSheet> = this.documentService.made;

    return made && !this.draft && !this.isRedrawHeld && this.editorService.sprite.value?.canCompose
      ? made.density
      : null;
  }

  /** Items read that the new sheet shows otherwise than the document says, by section. */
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

  /** Whether the new sheet held shows items otherwise than the document says, or lays them otherwise. */
  @Computed()
  private get isOutdated(): boolean {
    return (
      this.outdated.length > 0 ||
      (this.held !== null && !comparer.structural(this.held.edits, this.documentService.edits))
    );
  }

  /** Whether the new sheet held was made for another sheet than the open one, or for it as it was read before. */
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
   * @param density - Pixels a cell of the next sheet made is to have.
   */
  @BoundAction()
  public setDensity(density: number): void {
    this.chosenDensity = density === this.editorService.cellSize ? null : density;
  }

  /**
   * @param section - An item.
   * @returns Why the new sheet could not draw it again as it was last changed, or null.
   */
  public findFailure(section: string): Nullable<string> {
    return this.held?.failures.get(section) ?? null;
  }

  /** Takes the file's own pictures again, as a step; the new sheet is kept for a redo. */
  @BoundAction()
  public discard(): void {
    this.documentService.document.step("Discard new sheet", () => this.documentService.pictures.revert(["made"]));
  }

  /** Lets the new sheet held go. */
  @BoundAction()
  private release(): void {
    this.session.release();
    this.compose.reset();
    this.held = null;
  }

  /**
   * Takes what a run made in place of the last sheet made; one that made none changes nothing.
   *
   * @param drafting - How the run ended, or nothing where it failed.
   * @param drawn - How it drew the items; as their configs say for a run adopted after a reload, before any edit.
   * @returns Whether it made one.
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

  /** Makes a sheet from the items of the open one, and takes its pictures as a step once it is made. */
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
   * Makes again the new sheet the document asks for, as no step: the step that asked for it is already taken.
   *
   * @param density - Pixels a cell of it has.
   */
  @LeadingFlow("compose")
  private *restore(density: number): TFlow {
    yield* this.draw(density);
  }

  /**
   * Makes a sheet from the items of the open one, in place of the last one made once it is done.
   *
   * @param density - Pixels a cell of it has.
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
   * Draws the items the new sheet shows otherwise than the document says again, once its edits rest, in one call with
   * those drawn alike, and lays every item as the document does; what changes meanwhile is drawn next, and only the
   * latest of a slider's values ever is. A call that fails marks its items and goes on: each is tried again as it next
   * changes, and so are where items lie.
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
   * @returns How the document says items are drawn now.
   */
  private takeLooks(): IEquipmentDraftLooks {
    return { looks: this.documentService.looks, unsaved: { ...this.documentService.renders.changes } };
  }

  /**
   * Decodes the images of the new sheet shown that no other had, then releases those only others did; every one of them
   * while there is none.
   *
   * @param draftId - The new sheet's handle.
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
