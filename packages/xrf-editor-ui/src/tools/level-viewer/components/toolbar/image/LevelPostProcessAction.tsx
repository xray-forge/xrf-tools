import { useInjection } from "@wirestate/react";
import { AsyncState } from "@xrf/async";
import { LevelConsoleDefaults } from "@xrf/ipc/types/xrf-level-source";
import {
  ERenderBloomMode,
  ERenderColorSpace,
  ERenderLightLevel,
  RenderBloomMode,
  RenderColorSpace,
  RenderDisplayTransform,
  RenderLightLevel,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { Optional } from "@xrf/types";
import { EditorPopoverAction } from "@xrf/ui/editor/popover-action";
import { EditorPopoverContent } from "@xrf/ui/editor/popover-content";
import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { EditorPopoverCheckboxRow, EditorPopoverChoiceRow, EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { ExposureIcon } from "@xrf/ui/icons/exposure";
import { MenuItem } from "@xrf/ui/menu";
import { ReactElement, useCallback } from "react";

import { LevelModeSettingsSection } from "@/core/level/components/viewport/toolbar/LevelModeSettingsSection";
import { useLevelFeatureOverride } from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import {
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { ILevelConsoleProfile } from "@/core/level/lib/console-profile/level-console-profile";
import { ELevelConsoleProfileSource } from "@/core/level/lib/console-profile/level-console-profile-choice";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelViewService } from "@/core/level/services/level-view";
import { RenderSettingEntries } from "@/core/render/components/settings/RenderSettingEntries";
import { RenderSettingEntry } from "@/core/render/components/settings/RenderSettingEntry";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import {
  RENDER_BLOOM_MODE_OPTIONS,
  RENDER_ENHANCED_BLOOM_SETTINGS,
} from "@/core/render/lib/features/tone/render-bloom-choices";
import { RENDER_LIGHT_SETTINGS } from "@/core/render/lib/features/tone/render-color-space-choices";
import { RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/features/tone/render-exposure-choices";
import { RENDER_GRADING_SETTINGS } from "@/core/render/lib/features/tone/render-grading-choices";
import {
  TRenderExposureSettings,
  TRenderGradingSettings,
  TRenderLightSettings,
  TRenderMipChainBloomSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { LevelConsoleSliders } from "@/tools/level-viewer/components/toolbar/LevelConsoleSliders";
import {
  LEVEL_CONSOLE_BLOOM_FIELDS,
  LEVEL_CONSOLE_IMAGE_FIELDS,
  LEVEL_CONSOLE_TONEMAP_FIELDS,
} from "@/tools/level-viewer/lib/console-profile/level-console-fields";

/**
 * Select value for the values edited by hand.
 */
const EDITED: string = "edited";

/**
 * Console profile sources that are always listed.
 */
const BUILT_IN_SOURCES: ReadonlyArray<Exclude<ELevelConsoleProfileSource, ELevelConsoleProfileSource.CUSTOM>> = [
  ELevelConsoleProfileSource.GAME,
  ELevelConsoleProfileSource.XRF,
  ELevelConsoleProfileSource.ANOMALY,
  ELevelConsoleProfileSource.OPENXRAY,
  ELevelConsoleProfileSource.SETTINGS,
];

/**
 * Label of each built-in console profile.
 */
const BUILT_IN_LABELS: Readonly<
  Record<Exclude<ELevelConsoleProfileSource, ELevelConsoleProfileSource.CUSTOM>, string>
> = {
  [ELevelConsoleProfileSource.GAME]: "Game defaults",
  [ELevelConsoleProfileSource.XRF]: "XRF",
  [ELevelConsoleProfileSource.ANOMALY]: "Anomaly",
  [ELevelConsoleProfileSource.OPENXRAY]: "OpenXRay",
  [ELevelConsoleProfileSource.SETTINGS]: "Settings",
};

/**
 * Describes the state of the game's console defaults, to append to their label.
 *
 * @param defaults - Console defaults of the open level's game.
 * @returns A note that they are being read, unreadable or not shipped, or an empty string.
 */
function describeGameDefaults(defaults: AsyncState<LevelConsoleDefaults>): string {
  if (defaults.isLoading) {
    return " (reading)";
  }

  if (defaults.isFailed) {
    return " (unreadable, the engine's)";
  }

  return defaults.value && !defaults.value.isShipped ? " (none shipped, the engine's)" : "";
}

/**
 * Toolbar popover for the console profile's source, exposure, display, bloom, image corrections and debanding.
 *
 * The Lighting popover edits the profile's light scales.
 */
export function LevelPostProcessAction({
  "data-testid": dataTestId = "level-post-process-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const consoleProfileService: LevelConsoleProfileService = useInjection(LevelConsoleProfileService);
  const viewService: LevelViewService = useInjection(LevelViewService);
  const { features, drawn } = useLevelRenderFeatures();
  const { set: setBloom } = useLevelFeatureOverride("mipChainBloom");
  const onBloomReset: Optional<() => void> = useLevelFeatureReset("mipChainBloom");
  const { set: setGrading } = useLevelFeatureOverride("grading");

  // Bloom mode and the mip-chain bloom's settings.
  const bloom: TRenderMipChainBloomSettings = drawn.mipChainBloom;
  // Grading that linear lighting applies before its display transform.
  const grading: TRenderGradingSettings = drawn.grading;
  const isMipChainBloom: boolean = bloom.mode === ERenderBloomMode.MIP_CHAIN;
  // The view's colour space, or the settings'.
  const colorSpace: RenderColorSpace = drawn.colorSpace;
  const isLinear: boolean = colorSpace === ERenderColorSpace.LINEAR;
  const displayTransform: RenderDisplayTransform = drawn.displayTransform;
  const lightLevel: RenderLightLevel = drawn.lightLevel;
  const isPhysicalLevels: boolean = isLinear && lightLevel === ERenderLightLevel.PHYSICAL;

  const { choice, consoleProfile, defaults } = consoleProfileService;
  const picked: string = choice.source === ELevelConsoleProfileSource.CUSTOM ? EDITED : choice.source;
  const options: Array<IChoiceFormRowOption<string>> = [
    ...BUILT_IN_SOURCES.map((source) => ({
      label:
        source === ELevelConsoleProfileSource.GAME
          ? `${BUILT_IN_LABELS[source]}${describeGameDefaults(defaults)}`
          : BUILT_IN_LABELS[source],
      value: source as string,
    })),
    // Hand-edited values stay listed, so they can be selected again after another profile.
    ...(choice.custom ? [{ label: "Edited by hand", value: EDITED }] : []),
  ];

  const onPick = useCallback(
    (value: string): void => {
      const source = value === EDITED ? ELevelConsoleProfileSource.CUSTOM : BUILT_IN_SOURCES.find((it) => it === value);

      if (source) {
        consoleProfileService.setSource(source);
      }
    },
    [consoleProfileService]
  );

  const onEdit = useCallback(
    (edited: ILevelConsoleProfile): void => consoleProfileService.edit(edited),
    [consoleProfileService]
  );

  const onSetDisplay = useCallback(
    (part: Partial<TRenderLightSettings>): void => viewService.setFeatures({ ...features, ...part }),
    [viewService, features]
  );

  // The exposure belongs to the console profile, but its rows are declared as renderer settings.
  const onSetExposure = useCallback(
    (part: Partial<TRenderExposureSettings>): void =>
      consoleProfileService.edit({ ...consoleProfile, exposure: { ...consoleProfile.exposure, ...part } }),
    [consoleProfileService, consoleProfile]
  );

  const onEngineBloom = useCallback(
    (isEnabled: boolean): void =>
      consoleProfileService.edit({ ...consoleProfile, bloom: { ...consoleProfile.bloom, isEnabled } }),
    [consoleProfileService, consoleProfile]
  );

  const onBloomMode = useCallback((mode: RenderBloomMode): void => setBloom({ mode }), [setBloom]);

  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Post-processing"}
      description={`Exposure, bloom and image as ${options.find((it) => it.value === picked)?.label ?? "set"}`}
      icon={<ExposureIcon />}
      isActive={picked !== ELevelConsoleProfileSource.GAME || isMipChainBloom}
    >
      <EditorPopoverContent label={"Post-processing"} isWide>
        <EditorPopoverSelectRow
          data-testid={"level-post-process-source"}
          label={"Source"}
          description={
            "Where the exposure, bloom and image corrections come from, and the light scales under Lighting."
          }
          value={picked}
          renderValue={(value: string) => options.find((it) => it.value === value)?.label ?? value}
          onChange={onPick}
        >
          {options.map((option: IChoiceFormRowOption<string>) => (
            <MenuItem key={option.value} dense value={option.value}>
              {option.label}
            </MenuItem>
          ))}
        </EditorPopoverSelectRow>

        <EditorPopoverGroupSection label={"Exposure"}>
          <RenderSettingEntries
            settings={RENDER_EXPOSURE_SETTINGS}
            names={["isEnabled", "compensation", "skyAdaptation"]}
            group={consoleProfile.exposure}
            features={drawn}
            onSet={onSetExposure}
          />

          <LevelConsoleSliders
            fields={LEVEL_CONSOLE_TONEMAP_FIELDS}
            consoleProfile={consoleProfile}
            isLinear={isLinear}
            isPhysicalLevels={isPhysicalLevels}
            onEdit={onEdit}
          />
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Display"}
          note={
            isLinear
              ? describeRenderSettingChoice(RENDER_LIGHT_SETTINGS.displayTransform, displayTransform, drawn, drawn)
              : "Under linear lighting only."
          }
        >
          <RenderSettingEntry
            settings={RENDER_LIGHT_SETTINGS}
            name={"displayTransform"}
            group={drawn}
            features={drawn}
            onSet={onSetDisplay}
          />

          <RenderSettingEntries
            settings={RENDER_GRADING_SETTINGS}
            names={["contrast", "saturation"]}
            group={grading}
            features={drawn}
            onSet={setGrading}
          />
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection
          label={"Bloom"}
          note={describeRenderSettingChoice(RENDER_ENHANCED_BLOOM_SETTINGS.mode, bloom.mode, bloom, drawn)}
          resetLabel={LEVEL_SETTINGS_RESET_LABEL}
          onReset={onBloomReset}
        >
          <EditorPopoverChoiceRow
            label={"Mode"}
            options={RENDER_BLOOM_MODE_OPTIONS}
            value={bloom.mode}
            onChange={onBloomMode}
          />

          <EditorPopoverCheckboxRow
            label={"Engine bloom"}
            description={"The engine's bloom: blurs the frame's bright parts over it. Game setting: phase_bloom."}
            isChecked={consoleProfile.bloom.isEnabled}
            isDisabled={isMipChainBloom}
            onChange={onEngineBloom}
          />

          <LevelConsoleSliders
            fields={LEVEL_CONSOLE_BLOOM_FIELDS}
            consoleProfile={consoleProfile}
            isLinear={isLinear}
            isPhysicalLevels={isPhysicalLevels}
            isDisabled={isMipChainBloom}
            onEdit={onEdit}
          />

          <RenderSettingEntries
            settings={RENDER_ENHANCED_BLOOM_SETTINGS}
            names={["threshold", "exposure", "blur", "vibrance", "sky"]}
            group={bloom}
            features={drawn}
            onSet={setBloom}
          />
        </EditorPopoverGroupSection>

        <EditorPopoverGroupSection label={"Image"} description={"The engine's corrections of the finished frame."}>
          <LevelConsoleSliders
            fields={LEVEL_CONSOLE_IMAGE_FIELDS}
            consoleProfile={consoleProfile}
            isLinear={isLinear}
            isPhysicalLevels={isPhysicalLevels}
            onEdit={onEdit}
          />
        </EditorPopoverGroupSection>

        <LevelModeSettingsSection feature={"debanding"} />
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}
