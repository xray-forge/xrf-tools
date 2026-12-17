import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, Observable, reaction, RefObservable } from "@wirestate/mobx";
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
import { ICON_DENSITIES } from "@xrf/ipc/types/xrf-icon-renderer";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { isSamePath } from "@xrf/path";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { toFormatFilters } from "@/core/path/file-filters";
import { askToSave } from "@/core/path/native-dialog";
import { describeEquipmentSheet, IEquipmentSheetPicture } from "@/core/sprite-equipment/lib";
import { describeComposeOutcome } from "@/tools/sprite-equipment-editor/lib/draft";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDraftImages } from "./equipment-draft-images";

/** A new sheet, and the handle the backend holds it under. */
interface IHeldEquipmentDraft {
  sessionId: SessionId;
  metadata: EquipmentSheetDraftMetadata;
}

/**
 * The sheet made anew from the items of the open one, held apart from it until a person saves it, lets it go or has
 * another made: nothing is written before that, and a run that is stopped or fails leaves it as it was.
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

  /** Drawing one item of the new sheet again. */
  public readonly redrawing: CommandOperation<IHeldEquipmentDraft> = new CommandOperation(this.log);

  /** Pixels a person chose a cell to have, or none for as many as on the open sheet. */
  @Observable()
  private chosenDensity: Nullable<number> = null;

  /** The last sheet made, kept while another is. */
  @RefObservable()
  private held: Nullable<IHeldEquipmentDraft> = null;

  /** Items whose configs were saved since the new sheet, or the run making the next one, read them. */
  private readonly outdated: Set<string> = new Set();

  private followed: Array<() => void> = [];
  private readonly images: EquipmentDraftImages;

  public constructor(
    assetService: AssetService = inject(AssetService),
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService)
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
        () => this.isRedrawHeld,
        (isRedrawHeld: boolean) => {
          if (!isRedrawHeld) {
            void this.redrawOutdated();
          }
        }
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
   */
  @BoundAction()
  private hold(drafting: Nullable<EquipmentSheetDrafting>): void {
    if (drafting?.sessionId && drafting.draft) {
      this.held = { metadata: drafting.draft, sessionId: drafting.sessionId };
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

    this.log.info("Making an equipment sheet:", label, density);

    const completion: Nullable<TCommandCompletion<EquipmentSheetDrafting>> = yield* this.compose.run({
      describe: (outcome: IJobOutcome<EquipmentSheetDrafting>): IJobNotice => describeComposeOutcome(label, outcome),
      invoke: (id: string, progress) =>
        this.session.open((sessionId: SessionId) =>
          spriteEquipmentCommands.composeSprite({ density, sessionId, sheetId: sheet.sessionId }, id, progress)
        ),
      kind: SPRITE_EQUIPMENT_JOB_COMPOSE,
    });

    this.hold(completion?.result ?? null);
  }

  /**
   * Has an item of the new sheet drawn again as its configs now say, with those its configs draw alike: at once, or
   * once the sheet being made or written is done. Nothing is drawn where there is no new sheet.
   *
   * @param section - The section declaring the item.
   */
  @BoundAction()
  public redraw(section: string): void {
    this.outdated.add(section);
    void this.redrawOutdated();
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

  /** Draws the items saved since the new sheet was made again, one after another, as each makes a sheet of the last. */
  @LeadingFlow("redraw")
  private *redrawOutdated(): TFlow {
    for (const section of this.outdated) {
      const { draftId } = this;

      if (this.isRedrawHeld) {
        return;
      }

      this.outdated.delete(section);

      if (!draftId) {
        continue;
      }

      const completion: TCommandCompletion<IHeldEquipmentDraft> = yield* this.redrawing.run({
        command: () =>
          this.session.open(async (sessionId: SessionId) => ({
            metadata: await spriteEquipmentCommands.redrawDraft({ draftId, section, sessionId }),
            sessionId,
          })),
        failure: "Could not draw the item on the new sheet again",
        name: "Redraw equipment sheet item",
        subject: section,
      });

      if (completion.error === null) {
        this.held = completion.result;
      }
    }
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
