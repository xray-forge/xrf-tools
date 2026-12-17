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
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { ICON_DENSITIES, IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { isSamePath } from "@xrf/path";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { restIconEdit } from "@/core/icons/lib/icon-settings";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { toFormatFilters } from "@/core/path/file-filters";
import { askToSave } from "@/core/path/native-dialog";
import { describeEquipmentSheet, IEquipmentSheetPicture } from "@/core/sprite-equipment/lib";
import { describeComposeOutcome } from "@/tools/sprite-equipment-editor/lib/draft";
import {
  EquipmentDocumentService,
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
}

/** How items are to be drawn, as the document said when a drawing was asked for. */
interface IEquipmentDraftLooks {
  looks: ReadonlyMap<string, IconRenderConfig>;
  unsaved: Readonly<Partial<TEquipmentRenders>>;
}

/**
 * The sheet made anew from the items of the open one, held apart from it until a person saves it, lets it go or has
 * another made: nothing is written before that, and a run that is stopped or fails leaves it as it was. Items are drawn
 * as the document says, saved or not, and drawn again as that changes.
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

  public readonly saving: CommandOperation<null> = new CommandOperation(this.log);

  /** Drawing items of the new sheet again. */
  public readonly redrawing: CommandOperation<IHeldEquipmentDraft> = new CommandOperation(this.log);

  /** Pixels a person chose a cell to have, or none for as many as on the open sheet. */
  @Observable()
  private chosenDensity: Nullable<number> = null;

  /** The last sheet made, kept while another is. */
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

  /** The new sheet, or null while there is none made for the sheet open now. */
  @Computed()
  public get draft(): Nullable<EquipmentSheetDraftMetadata> {
    const draft: Nullable<EquipmentSheetDraftMetadata> = this.held?.metadata ?? null;

    return draft && draft.sheetId === this.editorService.sprite.snapshot?.sessionId ? draft : null;
  }

  /** Whether the new sheet can be neither saved, let go nor made again for now. */
  @Computed()
  public get isBusy(): boolean {
    return this.isRedrawHeld || this.redrawing.isLoading;
  }

  /** Whether items wait to be drawn again: the next sheet is being made, or this one written. */
  @Computed()
  private get isRedrawHeld(): boolean {
    return this.compose.isRunning || this.saving.isLoading;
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

  /** Whether the new sheet held was made for another sheet than the open one, or for it as it was read before. */
  @Computed()
  private get isLeftBehind(): boolean {
    return Boolean(this.held && this.editorService.sprite.snapshot && !this.draft);
  }

  /** The handle of the new sheet shown. */
  @Computed()
  private get draftId(): Nullable<SessionId> {
    return this.draft && (this.held?.sessionId ?? null);
  }

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => this.draftId, this.decode, { fireImmediately: true }),
      reaction(
        () => (this.isRedrawHeld ? [] : this.outdated),
        (outdated: Array<string>) => {
          if (outdated.length > 0) {
            void this.redrawOutdated();
          }
        },
        { equals: comparer.structural }
      ),
      reaction(
        () => this.isLeftBehind,
        (isLeftBehind: boolean) => {
          if (isLeftBehind) {
            this.discard();
          }
        }
      ),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
    this.images.retain(null);
    this.discard();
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

  /** Lets the new sheet go. */
  @BoundAction()
  public discard(): void {
    this.session.release();
    this.compose.reset();
    this.held = null;
  }

  /**
   * Takes what a run made in place of the last sheet made; one that made none changes nothing.
   *
   * @param drafting - How the run ended, or nothing where it failed.
   * @param drawn - How it drew the items; as their configs say for a run adopted after a reload, before any edit.
   */
  @BoundAction()
  private hold(
    drafting: Nullable<EquipmentSheetDrafting>,
    drawn: IEquipmentDraftLooks = { looks: new Map(), unsaved: {} }
  ): void {
    if (drafting?.sessionId && drafting.draft) {
      this.held = { ...drawn, failures: new Map(), metadata: drafting.draft, sessionId: drafting.sessionId };
    }
  }

  /** Makes a sheet from the items of the open one, in place of the last one made once it is done. */
  @LeadingFlow("compose")
  public *make(): TFlow {
    const { density } = this;
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;

    if (!sheet?.value.canCompose || this.isBusy) {
      return;
    }

    const label: string = describeEquipmentSheet(sheet.value.open.sheet);
    const drawn: IEquipmentDraftLooks = this.takeLooks();

    this.log.info("Making an equipment sheet:", label, density);

    const completion: Nullable<TCommandCompletion<EquipmentSheetDrafting>> = yield* this.compose.run({
      describe: (outcome: IJobOutcome<EquipmentSheetDrafting>): IJobNotice => describeComposeOutcome(label, outcome),
      invoke: (id: string, progress) =>
        this.session.open((sessionId: SessionId) =>
          spriteEquipmentCommands.composeSprite(
            { density, sessionId, sheetId: sheet.sessionId, unsaved: drawn.unsaved as TEquipmentRenders },
            id,
            progress
          )
        ),
      kind: SPRITE_EQUIPMENT_JOB_COMPOSE,
    });

    this.hold(completion?.result ?? null, drawn);
  }

  /** Asks where to keep the new sheet and writes it there; the open sheet is read again where that replaced it. */
  @LeadingFlow("saving")
  public *save(): TFlow {
    const replaced: Nullable<string> = this.editorService.sprite.value?.location.writeTarget ?? null;

    if (!this.draftId) {
      return;
    }

    const path: Nullable<string> = yield* call(
      askToSave({
        filters: toFormatFilters([EXrayExtension.DDS, EXrayExtension.PNG], (format: EXrayExtension) =>
          format === EXrayExtension.DDS ? "Texture" : "PNG image"
        ),
        start: replaced,
        title: "Save the new sheet",
      })
    );

    // Only now, as an item drawn again while the dialog was open made another sheet of the one shown.
    const { draftId } = this;

    if (!path || !draftId) {
      return;
    }

    const completion: TCommandCompletion<null> = yield* this.saving.run({
      command: () => spriteEquipmentCommands.saveDraft(draftId, path),
      failure: "Could not save the sheet",
      name: "Save equipment sheet",
      subject: path,
      success: () => ({ details: path, title: "Saved the equipment sheet" }),
    });

    if (completion.error === null && replaced && isSamePath(path, replaced)) {
      yield* call(this.editorService.refresh());
    }
  }

  /**
   * Draws the items the new sheet shows otherwise than the document says again, once its edits rest, in one call with
   * those drawn alike; what changes meanwhile is drawn next, and only the latest of a slider's values ever is. A call
   * that fails marks its items and goes on: each is tried again as it next changes.
   */
  @LeadingFlow()
  private *redrawOutdated(): TFlow {
    while (this.draftId && !this.isRedrawHeld && this.outdated.length > 0) {
      const drawn: IEquipmentDraftLooks = this.takeLooks();

      yield* call(restIconEdit());

      const { draftId, held, outdated: sections } = this;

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
          this.session.open(async (sessionId: SessionId) => ({
            failures,
            looks,
            metadata: await spriteEquipmentCommands.redrawDraft({
              draftId,
              sections,
              sessionId,
              unsaved: drawn.unsaved as TEquipmentRenders,
            }),
            sessionId,
            unsaved: drawn.unsaved,
          })),
        failure: "Could not draw the items on the new sheet again",
        name: "Redraw equipment sheet items",
        subject: sections.join(", "),
      });

      const { error } = completion;

      this.held =
        error === null
          ? completion.result
          : {
              ...held,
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
