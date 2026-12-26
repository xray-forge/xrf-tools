import { EventBus, inject, Injectable, OnDeprovision, OnProvision, ProvisionId } from "@wirestate/core";
import { BoundAction, Computed, Observable, RefObservable, runInAction } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { systemCommands } from "@xrf/ipc/commands/system";
import { ELeaveDecision } from "@xrf/ipc/types/xrf-editor-system";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ActiveDocumentService, IToolDocument } from "@/core/editing";
import { APPLICATION_SOURCE, emitNotification, ENotificationSeverity } from "@/core/notifications/lib";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";

/**
 * Action that abandons a document, waiting for the user's decision about that document.
 */
interface ILeaveRequest {
  readonly document: IToolDocument;
  readonly leave: () => void;
}

/**
 * Blocks navigation during running work, and asks to save, discard or stay before a document is abandoned.
 */
@Injectable()
export class ToolLifecycleService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  @Observable()
  public isSaving: boolean = false;

  @Observable()
  private busyOwners: ReadonlySet<string> = new Set();

  @RefObservable()
  private leaveRequest: Nullable<ILeaveRequest> = null;

  @Observable()
  private pendingExit: Nullable<() => void> = null;

  private savingRequest: Nullable<ILeaveRequest> = null;

  /**
   * Number of unsaved edits in the active document.
   */
  @Computed()
  public get unsavedCount(): number {
    return this.activeDocumentService.document?.unsavedCount ?? 0;
  }

  /**
   * Whether an operation runs, or the active document or the leave prompt is saving.
   */
  @Computed()
  public get isBusy(): boolean {
    return this.isSaving || this.busyOwners.size > 0 || Boolean(this.activeDocumentService.document?.isSaving);
  }

  /**
   * Whether a leave request waits for a decision.
   */
  @Computed()
  public get isLeavePending(): boolean {
    return this.pendingLeave !== null;
  }

  /**
   * Whether an exit requested during running work waits for a decision.
   */
  @Computed()
  public get isExitPending(): boolean {
    return this.pendingExit !== null;
  }

  /**
   * Whether the leave prompt offers a save, which stays true while that save runs.
   */
  @Computed()
  public get canSave(): boolean {
    return this.isSaving || Boolean(this.activeDocumentService.document?.canSave);
  }

  /**
   * Leave request waiting for a decision, or null once its document is no longer active.
   */
  @Computed()
  private get pendingLeave(): Nullable<ILeaveRequest> {
    return this.leaveRequest?.document === this.activeDocumentService.document ? this.leaveRequest : null;
  }

  public constructor(
    private readonly eventBus: EventBus = inject(EventBus),
    private readonly shellToolService: ShellToolService = inject(ShellToolService),
    private readonly activeDocumentService: ActiveDocumentService = inject(ActiveDocumentService)
  ) {}

  @OnProvision()
  public async onProvision(provisionId: ProvisionId): Promise<void> {
    this.log.info("Provisioning:", provisionId);
  }

  @OnDeprovision()
  public onDeprovision(provisionId: ProvisionId): void {
    this.log.info("Deprovisioning:", provisionId);

    runInAction(() => {
      this.busyOwners = new Set();
      this.leaveRequest = null;
      this.pendingExit = null;
      this.savingRequest = null;
      this.isSaving = false;
    });
  }

  /**
   * Sets whether one operation blocks navigation, leaving the blocks of others.
   *
   * @param owner - Id of the operation.
   * @param isBusy - Whether it is running.
   */
  @BoundAction()
  public setBusy(owner: string, isBusy: boolean): void {
    if (this.busyOwners.has(owner) === isBusy) {
      return;
    }

    const owners = new Set(this.busyOwners);

    if (isBusy) {
      owners.add(owner);
    } else {
      owners.delete(owner);
    }

    this.busyOwners = owners;
  }

  /**
   * Leaves at once without unsaved edits, asks when there are some, and refuses while busy or already asking.
   */
  @BoundAction()
  public requestLeave(leave: () => void): void {
    if (this.isBusy) {
      this.report(ELeaveDecision.REFUSED_WHILE_BUSY);

      return;
    }

    if (this.pendingLeave) {
      this.report(ELeaveDecision.IGNORED_WHILE_PENDING);

      return;
    }

    const { document } = this.activeDocumentService;

    if (document && document.unsavedCount > 0) {
      this.report(ELeaveDecision.ASKED_ABOUT_UNSAVED);

      // Each request is a new object, so a late save cannot complete a newer request.
      this.leaveRequest = { document, leave };
    } else {
      this.report(ELeaveDecision.LEFT);
      leave();
    }
  }

  /**
   * Exits as leaving does, but asks during running work instead of refusing, so the window can always be closed.
   */
  @BoundAction()
  public requestExit(exit: () => void): void {
    if (this.pendingLeave || this.pendingExit) {
      this.report(ELeaveDecision.IGNORED_WHILE_PENDING);

      return;
    }

    if (this.isBusy) {
      this.report(ELeaveDecision.ASKED_ABOUT_RUNNING_WORK);

      this.pendingExit = () => exit();
    } else {
      this.report(ELeaveDecision.EXIT_ASKED);
      this.requestLeave(exit);
    }
  }

  /**
   * Exits although work is still running, once the user chose to.
   */
  @BoundAction()
  public exitAnyway(): void {
    const exit = this.pendingExit;

    if (exit) {
      this.report(ELeaveDecision.EXITED_WHILE_BUSY);
    }

    this.pendingExit = null;
    exit?.();
  }

  /**
   * Declines the pending request, unless its save is still running.
   */
  @BoundAction()
  public stay(): void {
    if (this.pendingExit) {
      this.report(ELeaveDecision.KEPT_OPEN_WHILE_BUSY);
    }

    this.pendingExit = null;

    if (this.isSaving) {
      this.report(ELeaveDecision.STAY_REFUSED_WHILE_SAVING);
    } else {
      if (this.pendingLeave) {
        this.report(ELeaveDecision.KEPT_OPEN);
      }

      this.leaveRequest = null;
    }
  }

  /**
   * Runs the pending action without saving, once the user chose to discard.
   */
  @BoundAction()
  public discardAndLeave(): void {
    if (this.isBusy) {
      this.report(ELeaveDecision.DISCARD_REFUSED_WHILE_BUSY);

      return;
    }

    const request: Nullable<ILeaveRequest> = this.pendingLeave;

    if (request) {
      this.report(ELeaveDecision.DISCARDED);
    }

    this.leaveRequest = null;
    request?.leave();
  }

  /**
   * Saves, then leaves only when the save succeeded and the same request is still pending.
   */
  @BoundAction()
  public async saveAndLeave(): Promise<void> {
    const request: Nullable<ILeaveRequest> = this.pendingLeave;

    if (this.isBusy || !request?.document.canSave) {
      this.report(ELeaveDecision.SAVE_REFUSED, {
        isBusy: this.isBusy,
        hasRequest: Boolean(request),
        canSave: this.canSave,
      });

      return;
    }

    this.isSaving = true;
    this.savingRequest = request;

    this.report(ELeaveDecision.SAVING);

    try {
      const isWritten: boolean = await request.document.save();

      this.report(isWritten ? ELeaveDecision.SAVED : ELeaveDecision.SAVE_NOT_WRITTEN, {
        isCurrent: this.pendingLeave === request,
      });

      runInAction(() => {
        if (isWritten && this.pendingLeave === request) {
          this.leaveRequest = null;
          request.leave();
        }
      });
    } catch (error: unknown) {
      this.log.error("Failed to save before leaving:", error);
      this.report(ELeaveDecision.SAVE_FAILED);

      if (this.pendingLeave === request) {
        emitNotification(this.eventBus, {
          details: transformError(error).message,
          severity: ENotificationSeverity.ERROR,
          // The notice is credited to the open tool, as the tool's own notices are.
          source: this.shellToolService.tool?.id ?? APPLICATION_SOURCE,
          title: "Could not save before leaving",
        });
      }
    } finally {
      runInAction(() => {
        if (this.savingRequest === request) {
          this.savingRequest = null;
          this.isSaving = false;
        }
      });
    }
  }

  /**
   * Logs a decision about leaving, in the console and in the backend's log.
   *
   * @param decision - Decision to log.
   * @param details - Further values for the console only.
   */
  private report(decision: ELeaveDecision, ...details: Array<unknown>): void {
    this.log.info("Leave decision:", decision, this.shellToolService.tool?.id, this.unsavedCount, ...details);

    systemCommands
      .reportLeaveDecision(decision, this.unsavedCount)
      .catch((error: unknown) => this.log.warn("Cannot log leave decision:", decision, error));
  }
}
