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
import { RenderSettingsService } from "@/core/render/services/render-settings.service";
import { jsonCodec, LEVEL_CONSOLE_PROFILE_STORAGE_KEY, StoredValue } from "@/core/storage";

/**
 * How a level is exposed, lit and corrected: the game's console defaults, the settings', a built-in engine's, or a
 * console profile of the viewer's own, edited by hand. The choice is kept over runs.
 */
@Injectable()
export class LevelConsoleProfileService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly storedChoice: StoredValue<ILevelConsoleProfileChoice>;

  /** The open level's console defaults, read again where a commit lets the shipped ones go. */
  private readonly console: SessionPartResource<LevelConsoleDefaults>;

  /** The level whose game's defaults are held or being read. */
  private sessionId: Nullable<string> = null;

  /** Stops following the open level, while provisioned. */
  private unfollow: Nullable<() => void> = null;

  public constructor(
    eventBus: EventBus = inject(EventBus),
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {
    this.console = new SessionPartResource(eventBus, [LEVEL_CONSOLE_PART], levelsCommands.describeConsoleDefaults);
    // Built here rather than as a field, as reading a stored console profile takes the exposure the render settings
    // hold.
    this.storedChoice = new StoredValue(
      LEVEL_CONSOLE_PROFILE_STORAGE_KEY,
      jsonCodec((stored: unknown) => toLevelConsoleProfileChoice(stored, this.exposure))
    );
  }

  /** Where the console profile comes from, and the custom one's values. */
  @Computed()
  public get choice(): ILevelConsoleProfileChoice {
    return this.storedChoice.value;
  }

  /** What the open level's game ships as its console defaults: idle with no level open, then read, or failed to. */
  @Computed()
  public get defaults(): AsyncState<LevelConsoleDefaults> {
    return this.console.state;
  }

  /**
   * The engine the open level is read as, which a console profile the game leaves to its engine follows, as the weather
   * does; null with none open.
   */
  @Computed()
  public get engine(): Nullable<XrayEngine> {
    return this.loadService.level.value?.selected.value.engine.engine ?? null;
  }

  /**
   * The console profile the open level's game ships, its engine's own where the game leaves a command to it; null
   * before its defaults are read or with none open.
   */
  @Computed()
  public get game(): Nullable<ILevelConsoleProfile> {
    const defaults: Nullable<LevelConsoleDefaults> = this.defaults.value;

    return defaults && this.engine ? toGameLevelConsoleProfile(defaults, this.exposure, this.engine) : null;
  }

  /** The console profile the level is drawn with. */
  @Computed()
  public get consoleProfile(): ILevelConsoleProfile {
    return resolveLevelConsoleProfile(this.choice, this.game, this.exposure);
  }

  private get exposure(): TRenderExposureSettings {
    return this.renderSettingsService.rendererFeatures.exposure;
  }

  /** Reads each level's defaults as it opens, whether or not a viewport draws it. */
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
   * @param source - Where the console profile comes from; the values edited by hand only once some were, since editing
   * is what
   *   makes them.
   */
  @BoundAction()
  public setSource(source: ELevelConsoleProfileSource): void {
    if (source !== ELevelConsoleProfileSource.CUSTOM || this.choice.custom) {
      this.storedChoice.set({ ...this.choice, source });
    }
  }

  /**
   * Draws with values edited by hand, from whatever the console profile was.
   *
   * @param consoleProfile - The values.
   */
  @BoundAction()
  public edit(consoleProfile: ILevelConsoleProfile): void {
    this.storedChoice.set({ custom: consoleProfile, source: ELevelConsoleProfileSource.CUSTOM });
  }

  /**
   * Follows the console defaults of a level's game, read as the level opens and again as commits let them go.
   *
   * @param selected - The level open now, or null for none.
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
