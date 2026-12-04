import { inject, Injectable } from "@wirestate/core";
import { BoundAction, reaction } from "@wirestate/mobx";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { RenderViewportId } from "@xrf/ipc/types/xrf-renderer";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { WorldMusicCommand, WorldSoundReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";

/**
 * Shows the open level in the level viewer's native viewport, and asks the scene showing it what it plays. What is
 * shown is followed through `LevelResidencyService`, attached before it.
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
   * @returns What the level's scene plays and why, as the world schedules it and the audio hears it; null while no
   *   level is shown or no viewport is attached, and for a description that failed.
   */
  public describeSound(): Promise<Nullable<WorldSoundReport>> {
    return (
      this.viewport
        ?.ask("describeSound", (id: RenderViewportId) => levelsCommands.describeSound(id), null)
        .catch(() => null) ?? Promise.resolve(null)
    );
  }

  /**
   * @param command - How the level's music plays from now on: by the game's schedule, one track by hand, or the track
   *   playing from a point.
   * @returns Whether the world could: not while no level is shown, for a track the level does not have, or for a seek
   *   between tracks.
   */
  public commandMusic(command: WorldMusicCommand): Promise<boolean> {
    return (
      this.viewport
        ?.ask("commandMusic", (id: RenderViewportId) => levelsCommands.commandMusic(id, command), false)
        .catch(() => false) ?? Promise.resolve(false)
    );
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;

    return [
      this.loadService.followLevel(this.openLevel),
      // What is picked stays as the level streams afresh: the parts read again find it anew.
      this.loadService.followScene(this.residencyService.move),
      // The scene's keys act on it only while it has the keyboard.
      reaction(
        () => host.isFocused,
        (isFocused: boolean) => this.viewportService.noteSceneFocused(isFocused)
      ),
      () => this.release(),
    ];
  }

  private release(): void {
    this.viewport = null;
  }

  @BoundAction()
  private openLevel(selected: Nullable<SessionSnapshot<SelectedLevelDescription>>): void {
    const sessionId: Nullable<SessionId> = selected?.sessionId ?? null;

    // A level read again in its session stays shown: the scene it streams as moves apart (`followScene`).
    if (!this.residencyService.open(sessionId, this.loadService.scene)) {
      return;
    }

    // Another level's surfaces and objects are numbered afresh.
    this.viewportService.notePicked(null);
    this.viewportService.revealAll();

    this.residencyService.show((viewport: NativeViewport) =>
      viewport.ask("showLevel", (id: RenderViewportId) => levelsCommands.showLevel(id, sessionId), null)
    );
  }
}
