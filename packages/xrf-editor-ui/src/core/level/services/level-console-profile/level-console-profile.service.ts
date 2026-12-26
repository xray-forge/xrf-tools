import { EventBus, inject, Injectable, OnDeprovision, OnProvision } from "@wirestate/core";
import { BoundAction, Computed } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SessionPartResource } from "@xrf/ipc/session";
import { XrayEngine } from "@xrf/ipc/types/xrf-engine-target";
import { LEVEL_CONSOLE_PART, LevelConsoleDefaults, SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import {
  ILevelConsoleProfile,
  toGameLevelConsoleProfile,
} from "@/core/level/lib/console-profile/level-console-profile";
import {
  ELevelConsoleProfileSource,
  ILevelConsoleProfileChoice,
  resolveLevelConsoleProfile,
  toLevelConsoleProfileChoice,
} from "@/core/level/lib/console-profile/level-console-profile-choice";
import { LevelLoadService } from "@/core/level/services/level-load";
import { TRenderExposureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { jsonCodec, LEVEL_CONSOLE_PROFILE_STORAGE_KEY, StoredValue } from "@/core/storage";

/**
 * Service for the console profile of the level viewer: its stored choice, and the defaults of the open level's game.
 */
@Injectable()
export class LevelConsoleProfileService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly storedChoice: StoredValue<ILevelConsoleProfileChoice>;

  /** Console defaults of the open level's game, read again after a change makes them stale. */
  private readonly console: SessionPartResource<LevelConsoleDefaults>;

  /** Session whose game defaults are held or being read. */
  private sessionId: Nullable<string> = null;

  /** Stops following the open level, or null while not provisioned. */
  private unfollow: Nullable<() => void> = null;

  public constructor(
    eventBus: EventBus = inject(EventBus),
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {
    this.console = new SessionPartResource(eventBus, [LEVEL_CONSOLE_PART], levelsCommands.describeConsoleDefaults);
    // Created here because reading a stored profile needs the exposure of the render settings service.
    this.storedChoice = new StoredValue(
      LEVEL_CONSOLE_PROFILE_STORAGE_KEY,
      jsonCodec((stored: unknown) => toLevelConsoleProfileChoice(stored, this.exposure))
    );
  }

  /**
   * Stored choice of the console profile, with the custom values.
   */
  @Computed()
  public get choice(): ILevelConsoleProfileChoice {
    return this.storedChoice.value;
  }

  /**
   * Console defaults of the open level's game, idle while no level is open.
   */
  @Computed()
  public get defaults(): AsyncState<LevelConsoleDefaults> {
    return this.console.state;
  }

  /**
   * Engine the open level is read as, or null while none is open.
   *
   * It supplies the values that the game leaves out.
   */
  @Computed()
  public get engine(): Nullable<XrayEngine> {
    return this.loadService.level.value?.selected.value.engine.engine ?? null;
  }

  /**
   * Console profile of the open level's game, or null before its defaults are read or while no level is open.
   */
  @Computed()
  public get game(): Nullable<ILevelConsoleProfile> {
    const defaults: Nullable<LevelConsoleDefaults> = this.defaults.value;

    return defaults && this.engine ? toGameLevelConsoleProfile(defaults, this.exposure, this.engine) : null;
  }

  /**
   * Console profile the level is drawn with.
   */
  @Computed()
  public get consoleProfile(): ILevelConsoleProfile {
    return resolveLevelConsoleProfile(this.choice, this.game, this.exposure);
  }

  private get exposure(): TRenderExposureSettings {
    return this.renderSettingsService.rendererFeatures.exposure;
  }

  /**
   * Starts reading the defaults of each level that opens, with or without a viewport.
   */
  @OnProvision()
  public onProvision(): void {
    this.unfollow = this.loadService.followLevel((selected) => void this.open(selected));
  }

  @OnDeprovision()
  public onDeprovision(): void {
    this.unfollow?.();
    this.unfollow = null;
    this.sessionId = null;
    this.console.detach();
  }

  /**
   * Chooses the source of the console profile.
   *
   * @param source - New source; the custom one is ignored until values were edited.
   */
  @BoundAction()
  public setSource(source: ELevelConsoleProfileSource): void {
    if (source !== ELevelConsoleProfileSource.CUSTOM || this.choice.custom) {
      this.storedChoice.set({ ...this.choice, source });
    }
  }

  /**
   * Stores edited values and switches to the custom profile.
   *
   * @param consoleProfile - Edited values.
   */
  @BoundAction()
  public edit(consoleProfile: ILevelConsoleProfile): void {
    this.storedChoice.set({ custom: consoleProfile, source: ELevelConsoleProfileSource.CUSTOM });
  }

  /**
   * Follows the console defaults of the open level's game.
   *
   * @param selected - Open level, or null for none.
   */
  private async open(selected: Nullable<SessionSnapshot<SelectedLevelDescription>>): Promise<void> {
    const sessionId: Nullable<string> = selected?.sessionId ?? null;

    if (sessionId === this.sessionId) {
      return;
    }

    this.sessionId = sessionId;

    if (!sessionId) {
      this.console.detach();

      return;
    }

    await this.console.attach(sessionId);

    if (this.sessionId === sessionId && this.console.error) {
      this.log.warn(
        "The game's console defaults cannot be read, so its levels look as the settings say:",
        this.console.error
      );
    }
  }
}
