import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, Computed, reaction } from "@wirestate/mobx";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SelectedSceneDescription } from "@xrf/ipc/types/xrf-editor-levels";
import { RenderViewOptions, RenderViewportId } from "@xrf/ipc/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { WorldToggles } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { ILevelScene } from "@/core/level/lib/load/level-scene";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { toRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { INativeViewportBehavior } from "@/core/render/services/native-viewport";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { toLevelEditorHelperRenderOptions } from "@/tools/level-editor/lib/helpers/level-editor-helper-options";
import {
  DEFAULT_LEVEL_EDITOR_LIGHTING,
  toLevelEditorViewOptions,
  toLevelEditorWorldToggles,
} from "@/tools/level-editor/lib/render/level-editor-render";
import { LevelEditorHelpersService } from "@/tools/level-editor/services/level-editor-helpers";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/level-editor/services/level-editor-selection";

/**
 * Shows the open scene in the editor's native viewport, under the editor's light, with the Show action's helpers and
 * the hidden objects left out. What is shown is followed through `LevelResidencyService`, attached before it.
 */
@Injectable()
export class LevelEditorRenderService implements INativeViewportBehavior {
  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    private readonly helpersService: LevelEditorHelpersService = inject(LevelEditorHelpersService),
    private readonly selectionService: LevelEditorSelectionService = inject(LevelEditorSelectionService),
    private readonly viewService: LevelViewService = inject(LevelViewService),
    private readonly residencyService: LevelResidencyService = inject(LevelResidencyService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /**
   * The scene's view options: the settings' features under the editor's light, with helpers and targets as switched.
   */
  @Computed()
  public get options(): RenderViewOptions {
    const { renderSettingsService, viewService, helpersService, selectionService } = this;
    const { hidden, hovered, selectedId } = selectionService;

    return toLevelEditorViewOptions({
      features: renderSettingsService.rendererFeatures,
      helpers: toLevelEditorHelperRenderOptions(helpersService.helpers, { hidden, hovered, selected: selectedId }),
      lighting: DEFAULT_LEVEL_EDITOR_LIGHTING,
      output: toRenderOutput(renderSettingsService.renderResolution, renderSettingsService.renderOutputScale),
      surfaces: viewService.options,
    });
  }

  public attach(viewport: NativeViewport): Array<() => void> {
    return [
      reaction(
        () => this.options,
        (options: RenderViewOptions) => viewport.setViewOptions(options),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction(
        () =>
          toLevelEditorWorldToggles({
            hidden: this.selectionService.hidden,
            helpers: this.helpersService.helpers,
            isCollisionShown: this.helpersService.isCollisionShown,
            isEditorOnlyShown: this.helpersService.isEditorOnlyShown,
          }),
        (toggles: WorldToggles) => viewport.setWorldToggles(toggles),
        { equals: comparer.structural, fireImmediately: true }
      ),
      reaction((): Nullable<SessionId> => this.sceneService.scene.snapshot?.sessionId ?? null, this.showScene, {
        fireImmediately: true,
      }),
    ];
  }

  /**
   * Shows the open scene's session, or nothing once it closes.
   *
   * A session is shown once: the backend moves its scene through every commit in place, under the same renderer scene,
   * so a later snapshot of it shows without asking again.
   *
   * @param sessionId - The open scene's session, or null for none open.
   */
  @BoundAction()
  private showScene(sessionId: Nullable<SessionId>): void {
    const selected: Nullable<SessionSnapshot<SelectedSceneDescription>> = this.sceneService.scene.snapshot;
    const scene: Nullable<ILevelScene> = selected
      ? { revision: selected.revision, sessionId: selected.sessionId }
      : null;

    if (!this.residencyService.open(sessionId, scene)) {
      return;
    }

    this.residencyService.show((viewport: NativeViewport) =>
      viewport.ask("showScene", (id: RenderViewportId) => levelsCommands.showScene(id, sessionId), null)
    );
  }
}
