import { inject, Injectable } from "@wirestate/core";
import { BoundAction } from "@wirestate/mobx";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { RenderViewportId } from "@xrf/ipc/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { WorldMusicCommand, WorldSoundReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior } from "@/core/render/services/native-viewport";

/**
 * Service that shows the open level in the native viewport and controls its sound.
 *
 * It must be attached after `LevelResidencyService`, which follows the shown scene.
 */
@Injectable()
export class LevelRenderService implements INativeViewportBehavior {
  private viewport: Nullable<NativeViewport> = null;

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly viewportService: LevelViewportService = inject(LevelViewportService),
    private readonly residencyService: LevelResidencyService = inject(LevelResidencyService)
  ) {}

  /**
   * Describes the sounds the level's scene plays and why.
   *
   * @returns The report, or null when no level is shown, no viewport is attached or the request fails.
   */
  public describeSound(): Promise<Nullable<WorldSoundReport>> {
    return (
      this.viewport
        ?.ask("describeSound", (id: RenderViewportId) => levelsCommands.describeSound(id), null)
        .catch(() => null) ?? Promise.resolve(null)
    );
  }

  /**
   * Controls the level's music.
   *
   * @param command - Follow the game's schedule, play one track, or seek in the current track.
   * @returns Whether it was applied; false while no level is shown, for an unknown track, or for a seek between tracks.
   */
  public commandMusic(command: WorldMusicCommand): Promise<boolean> {
    return (
      this.viewport
        ?.ask("commandMusic", (id: RenderViewportId) => levelsCommands.commandMusic(id, command), false)
        .catch(() => false) ?? Promise.resolve(false)
    );
  }

  public attach(viewport: NativeViewport): Array<() => void> {
    this.viewport = viewport;

    return [
      this.loadService.followLevel(this.openLevel),
      // Picks are kept here, since the new parts find them again.
      this.loadService.followScene(this.residencyService.move),
      () => this.release(),
    ];
  }

  private release(): void {
    this.viewport = null;
  }

  @BoundAction()
  private openLevel(selected: Nullable<SessionSnapshot<SelectedLevelDescription>>): void {
    const sessionId: Nullable<SessionId> = selected?.sessionId ?? null;

    // A level read again in its session stays shown; `followScene` reports its new scene.
    if (!this.residencyService.open(sessionId, this.loadService.scene)) {
      return;
    }

    // Another level numbers its surfaces and objects differently.
    this.viewportService.notePicked(null);
    this.viewportService.revealAll();

    this.residencyService.show((viewport: NativeViewport) =>
      viewport.ask("showLevel", (id: RenderViewportId) => levelsCommands.showLevel(id, sessionId), null)
    );
  }
}
