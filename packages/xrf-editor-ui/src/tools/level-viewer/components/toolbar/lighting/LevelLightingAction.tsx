import { useInjection } from "@wirestate/react";
import {
  ERenderColorSpace,
  ERenderLightLevel,
  RenderColorSpace,
  RenderLightLevel,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { EditorPopoverAction } from "@xrf/ui/editor/popover-action";
import { EditorPopoverContent } from "@xrf/ui/editor/popover-content";
import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { LightbulbIcon } from "@xrf/ui/icons/lightbulb";
import { ReactElement, useCallback } from "react";

import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { ILevelConsoleProfile } from "@/core/level/lib/console-profile/level-console-profile";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelViewService } from "@/core/level/services/level-view";
import { RenderSettingEntry } from "@/core/render/components/settings/RenderSettingEntry";
import {
  explainRenderColorSpace,
  RENDER_LIGHT_SETTINGS,
} from "@/core/render/lib/features/tone/render-color-space-choices";
import {
  explainRenderLightLevel,
  RENDER_LIGHT_LEVEL_OPTIONS,
} from "@/core/render/lib/features/tone/render-light-level-choices";
import { TRenderLightSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { LevelConsoleSliders } from "@/tools/level-viewer/components/toolbar/LevelConsoleSliders";
import { LEVEL_CONSOLE_LIGHT_SCALE_FIELDS } from "@/tools/level-viewer/lib/console-profile/level-console-fields";

/**
 * The lighting popover: what the view lights in and at which levels, the sun's tint, and the console profile's scales
 * of the sun, hemisphere and ambient, which the post-processing source presets along with the rest of the profile.
 */
export function LevelLightingAction({
  "data-testid": dataTestId = "level-lighting-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const consoleProfileService: LevelConsoleProfileService = useInjection(LevelConsoleProfileService);
  const viewService: LevelViewService = useInjection(LevelViewService);
  const { features, drawn } = useLevelRenderFeatures();

  // What the view lights in: its own choice, else the settings'.
  const colorSpace: RenderColorSpace = drawn.colorSpace;
  const isLinear: boolean = colorSpace === ERenderColorSpace.LINEAR;
  const lightLevel: RenderLightLevel = drawn.lightLevel;
  const isPhysicalLevels: boolean = isLinear && lightLevel === ERenderLightLevel.PHYSICAL;

  const onSetLight = useCallback(
    (part: Partial<TRenderLightSettings>): void => viewService.setFeatures({ ...features, ...part }),
    [viewService, features]
  );

  const onEdit = useCallback(
    (edited: ILevelConsoleProfile): void => consoleProfileService.edit(edited),
    [consoleProfileService]
  );

  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Lighting"}
      description={isLinear ? "Linear lighting" : "Gamma lighting, as the engine lights"}
      icon={<LightbulbIcon />}
      isActive={isLinear}
    >
      <EditorPopoverContent label={"Lighting"}>
        <EditorPopoverGroupSection label={"Light"} note={explainRenderColorSpace(colorSpace)}>
          <RenderSettingEntry
            settings={RENDER_LIGHT_SETTINGS}
            name={"colorSpace"}
            group={drawn}
            features={drawn}
            onSet={onSetLight}
          />

          <RenderSettingEntry
            settings={RENDER_LIGHT_SETTINGS}
            name={"lightLevel"}
            group={drawn}
            features={drawn}
            options={RENDER_LIGHT_LEVEL_OPTIONS}
            onSet={onSetLight}
          />

          {isLinear ? <EditorPopoverNote>{explainRenderLightLevel(lightLevel)}</EditorPopoverNote> : null}

          <RenderSettingEntry
            settings={RENDER_LIGHT_SETTINGS}
            name={"sunTint"}
            group={drawn}
            features={drawn}
            onSet={onSetLight}
          />
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Light scales"}
          note={"Preset by the post-processing source; editing one edits the profile by hand."}
        >
          <LevelConsoleSliders
            fields={LEVEL_CONSOLE_LIGHT_SCALE_FIELDS}
            consoleProfile={consoleProfileService.consoleProfile}
            isLinear={isLinear}
            isPhysicalLevels={isPhysicalLevels}
            onEdit={onEdit}
          />
        </EditorPopoverGroupSection>
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}
