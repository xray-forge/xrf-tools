import { Optional } from "@xrf/types";
import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { useLevelFeatureOverride } from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import {
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { ILevelFeatureOptions, toLevelModeFeature } from "@/core/level/lib/features/level-feature-options";
import {
  ILevelModeFeature,
  LEVEL_MODE_FEATURES,
  TLevelModeFeatureKey,
} from "@/core/level/lib/features/level-mode-features";
import { RenderSettingEntries } from "@/core/render/components/settings/RenderSettingEntries";
import { describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

export interface ILevelModeSettingsSectionProps<K extends TLevelModeFeatureKey> extends BaseComponentProps {
  feature: K;
}

/**
 * Popover section for a feature with two modes (`LEVEL_MODE_FEATURES`): a toggle between them, a note on the current
 * one and the values of the tuned mode.
 */
export function LevelModeSettingsSection<K extends TLevelModeFeatureKey>({
  "data-testid": dataTestId = "level-mode-settings-section",
  id,
  className,
  feature,
}: ILevelModeSettingsSectionProps<K>): ReactElement {
  const { settings, features, drawn } = useLevelRenderFeatures();
  const { set } = useLevelFeatureOverride(feature);
  const onReset: Optional<() => void> = useLevelFeatureReset(feature);

  const offered: ILevelModeFeature<K> = LEVEL_MODE_FEATURES[feature];
  const value: IRenderFeatureSettings[K] = toLevelModeFeature(feature, settings, features);
  const isOn: boolean = value.mode === offered.on;

  return (
    <EditorPopoverGroupSection
      data-testid={dataTestId}
      id={id}
      className={className}
      label={offered.label}
      note={describeRenderSettingChoice(offered.settings.mode, value.mode, value, drawn)}
      isOn={isOn}
      resetLabel={LEVEL_SETTINGS_RESET_LABEL}
      onToggle={() => set({ mode: isOn ? offered.off : offered.on } as ILevelFeatureOptions[K])}
      onReset={onReset}
    >
      <RenderSettingEntries
        settings={offered.settings}
        names={offered.names}
        group={value}
        features={drawn}
        onSet={(part: Partial<IRenderFeatureSettings[K]>) => set(part as ILevelFeatureOptions[K])}
      />
    </EditorPopoverGroupSection>
  );
}
