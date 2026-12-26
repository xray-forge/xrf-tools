import { comparer } from "@wirestate/mobx";
import { formatCentimetres, formatNumber } from "@xrf/format";
import { ICON_PRESETS, IconPresetEntry } from "@xrf/ipc/types/xrf-icon-renderer";
import { usePartialChange } from "@xrf/react/partial-change";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverChoiceRow, EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback } from "react";

import { IconColorRow } from "@/core/icons/components/IconColorRow";
import { IconLightControls } from "@/core/icons/components/IconLightControls";
import { ICON_LIMITS, TIconLook } from "@/core/icons/lib/icon-settings";

const PRESET_OPTIONS = ICON_PRESETS.map(({ label, preset }: IconPresetEntry) => ({ label, value: preset }));

/**
 * Value of no preset, shown once a look is changed.
 */
const NO_PRESET: string = "";

function formatStrength(value: number): string {
  return formatNumber(value, 2);
}

/**
 * Finds the preset equal to a look, or undefined once the look is changed.
 */
function findPreset(look: TIconLook): IconPresetEntry | undefined {
  return ICON_PRESETS.find((it: IconPresetEntry) => comparer.structural(it.look, look));
}

interface IIconLookControlsProps extends BaseComponentProps {
  look: TIconLook;
  /** Look its values reset to. */
  defaults: TIconLook;
  onChange: (look: TIconLook) => void;
}

/**
 * Controls of an icon's lighting and tone: a preset for the whole look, then each tone and light.
 */
export function IconLookControls({
  "data-testid": dataTestId = "icon-look-controls",
  id,
  className,
  look,
  defaults,
  onChange,
}: IIconLookControlsProps): ReactElement {
  const onSet = usePartialChange(look, onChange);
  const onReset = useCallback(() => onChange(defaults), [defaults, onChange]);

  const onPresetChange = useCallback(
    (chosen: string) => {
      const next = ICON_PRESETS.find((it: IconPresetEntry) => it.preset === chosen);

      if (next) {
        onChange(next.look as TIconLook);
      }
    },
    [onChange]
  );

  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <EditorPanelSection title={"Look"}>
        <EditorPopoverChoiceRow
          label={"Preset"}
          description={"Every light and tone below at once; the dark metal one bleaches pale items"}
          options={PRESET_OPTIONS}
          value={findPreset(look)?.preset ?? NO_PRESET}
          onReset={comparer.structural(look, defaults) ? undefined : onReset}
          resetLabel={`Reset to default: ${findPreset(defaults)?.label ?? "as configured"}`}
          onChange={onPresetChange}
        />

        <EditorPopoverSliderRow
          label={"Contrast"}
          value={look.contrast}
          {...ICON_LIMITS.look.contrast}
          format={formatStrength}
          onChange={(contrast) => onSet({ contrast })}
        />

        <EditorPopoverSliderRow
          label={"Saturation"}
          value={look.saturation}
          {...ICON_LIMITS.look.saturation}
          format={formatStrength}
          onChange={(saturation) => onSet({ saturation })}
        />

        <EditorPopoverSliderRow
          label={"Reflections"}
          description={"How strongly metal and gloss mirror the light panels of a photo studio"}
          value={look.reflections}
          {...ICON_LIMITS.look.reflections}
          format={formatStrength}
          onChange={(reflections) => onSet({ reflections })}
        />

        <EditorPopoverSliderRow
          label={"Sharpness"}
          description={"How crisp the picture's detail is made once it is drawn; a live view does not show it"}
          value={look.sharpness}
          {...ICON_LIMITS.look.sharpness}
          format={formatStrength}
          onChange={(sharpness) => onSet({ sharpness })}
        />

        <EditorPopoverSliderRow
          label={"Glow"}
          description={"How strongly a glow that covers nothing is kept, so it still shows over a light background"}
          value={look.glow}
          {...ICON_LIMITS.look.glow}
          format={formatStrength}
          onChange={(glow) => onSet({ glow })}
        />

        <EditorPopoverSliderRow
          label={"Bounce"}
          description={"How much light the model's surfaces throw onto each other"}
          value={look.bounce}
          {...ICON_LIMITS.look.bounce}
          format={formatStrength}
          onChange={(bounce) => onSet({ bounce })}
        />

        <EditorPopoverSliderRow
          label={"Occlusion"}
          description={"How dark creases and gaps get"}
          value={look.occlusionStrength}
          {...ICON_LIMITS.look.occlusionStrength}
          format={formatStrength}
          onChange={(occlusionStrength) => onSet({ occlusionStrength })}
        />

        <EditorPopoverSliderRow
          label={"Reach"}
          description={"How far from a surface others still darken it"}
          value={look.occlusionRadius}
          {...ICON_LIMITS.look.occlusionRadius}
          format={formatCentimetres}
          isDisabled={look.occlusionStrength === 0}
          onChange={(occlusionRadius) => onSet({ occlusionRadius })}
        />
      </EditorPanelSection>

      <IconLightControls
        title={"Key light"}
        caption={"The main light, the only one casting shadows"}
        role={"key"}
        light={look.key}
        fallback={defaults.key}
        onChange={(key) => onSet({ key })}
      />

      <IconLightControls
        title={"Rim light"}
        caption={"Draws the model's edge out of the background"}
        role={"rim"}
        light={look.rim}
        fallback={defaults.rim}
        onChange={(rim) => onSet({ rim })}
      />

      <IconLightControls
        title={"Fill light"}
        caption={"Lifts the shadows the key light leaves"}
        role={"fill"}
        light={look.fill}
        fallback={defaults.fill}
        onChange={(fill) => onSet({ fill })}
      />

      <EditorPanelSection title={"Ambient"} caption={"Even light from every side"}>
        <EditorPopoverSliderRow
          label={"Strength"}
          value={look.ambientIntensity}
          {...ICON_LIMITS.look.ambientIntensity}
          format={formatStrength}
          onChange={(ambientIntensity) => onSet({ ambientIntensity })}
        />

        <IconColorRow
          value={look.ambientColor}
          fallback={defaults.ambientColor}
          onChange={(ambientColor) => onSet({ ambientColor })}
        />
      </EditorPanelSection>
    </div>
  );
}
