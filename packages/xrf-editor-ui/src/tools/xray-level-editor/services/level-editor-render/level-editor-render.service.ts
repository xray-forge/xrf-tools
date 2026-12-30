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
import { toLevelEditorHelperRenderOptions } from "@/tools/xray-level-editor/lib/helpers/level-editor-helper-options";
import {
  DEFAULT_LEVEL_EDITOR_LIGHTING,
  toLevelEditorViewOptions,
  toLevelEditorWorldToggles,
} from "@/tools/xray-level-editor/lib/render/level-editor-render";
import { LevelEditorHelpersService } from "@/tools/xray-level-editor/services/level-editor-helpers";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/xray-level-editor/services/level-editor-selection";

/**
 * Shows the open scene in the native viewport under the editor's light, with the helper switches and hidden objects.
 *
 * It shows scenes through `LevelResidencyService`, which must be attached first.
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
   * View options of the scene: the settings' features, the editor's light and the helpers with their targets.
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
   * Shows the scene of a session, or nothing once it closes.
   *
   * A session is shown once, since the backend applies its commits to the same renderer scene.
   *
   * @param sessionId - Session of the open scene, or null when none is open.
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
