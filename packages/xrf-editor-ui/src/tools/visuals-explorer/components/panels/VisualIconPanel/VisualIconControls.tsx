import { comparer } from "@wirestate/mobx";
import { formatCentimetres, formatDegrees, formatNumber, formatPercent } from "@xrf/format";
import { INVENTORY_ICON_GRID_SQUARE_BASE } from "@xrf/ipc/types/xrf-sprite";
import { usePartialChange } from "@xrf/react/partial-change";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverChoiceRow, EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ISliderReferenceSource, SliderReferenceContext } from "@xrf/ui/form/reference-slider";
import { ReactElement, useCallback } from "react";

import { readRenderFeatureNumber, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import {
  DEFAULT_VISUAL_ICON_SETTINGS,
  IVisualIconPreset,
  IVisualIconSettings,
  TVisualIconLook,
  VISUAL_ICON_DENSITIES,
  VISUAL_ICON_LIMITS,
  VISUAL_ICON_PRESETS,
} from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

import { VisualIconAddons } from "./VisualIconAddons";
import { VisualIconColorRow } from "./VisualIconColorRow";
import { VisualIconLightControls } from "./VisualIconLightControls";

/** What each slider is marked by and goes back to. */
const DEFAULT_REFERENCE: ISliderReferenceSource = {
  label: "default",
  resolve: (path: TRenderFeaturePath) => readRenderFeatureNumber(DEFAULT_VISUAL_ICON_SETTINGS, path),
};

const DENSITY_OPTIONS = VISUAL_ICON_DENSITIES.map((density: number) => ({
  label: String(density),
  value: String(density),
}));

const PRESET_OPTIONS = VISUAL_ICON_PRESETS.map(({ id, label }: IVisualIconPreset) => ({ label, value: id }));

/** Names no preset, so none reads as chosen once a look is changed. */
const NO_PRESET: string = "";

function formatStrength(value: number): string {
  return formatNumber(value, 2);
}

interface IVisualIconControlsProps extends BaseComponentProps {
  settings: IVisualIconSettings;
  onChange: (settings: IVisualIconSettings) => void;
}

/**
 * Everything an icon is made by, each value with its way back to the default, under the addons the weapon is shown with.
 */
export function VisualIconControls({
  "data-testid": dataTestId = "visual-icon-controls",
  id,
  className,
  settings,
  onChange,
}: IVisualIconControlsProps): ReactElement {
  const { density, look } = settings;
  const preset: string =
    VISUAL_ICON_PRESETS.find((it: IVisualIconPreset) => comparer.structural(it.look, look))?.id ?? NO_PRESET;

  const onSet = usePartialChange(settings, onChange);
  const onLookChange = useCallback((next: TVisualIconLook) => onSet({ look: next }), [onSet]);
  const onSetLook = usePartialChange(look, onLookChange);

  const onDensityReset = useCallback(() => onSet({ density: DEFAULT_VISUAL_ICON_SETTINGS.density }), [onSet]);
  const onLookReset = useCallback(() => onSet({ look: DEFAULT_VISUAL_ICON_SETTINGS.look }), [onSet]);

  const onPresetChange = useCallback(
    (chosen: string) => {
      const next = VISUAL_ICON_PRESETS.find((it: IVisualIconPreset) => it.id === chosen);

      if (next) {
        onSet({ look: next.look });
      }
    },
    [onSet]
  );

  return (
    <SliderReferenceContext.Provider value={DEFAULT_REFERENCE}>
      <div data-testid={dataTestId} id={id} className={className}>
        <VisualIconAddons />

        <EditorPanelSection title={"Size"}>
          <EditorPopoverSliderRow
            label={"Cells wide"}
            value={settings.columns}
            {...VISUAL_ICON_LIMITS.columns}
            format={String}
            onChange={(columns) => onSet({ columns })}
          />

          <EditorPopoverSliderRow
            label={"Cells high"}
            value={settings.rows}
            {...VISUAL_ICON_LIMITS.rows}
            format={String}
            onChange={(rows) => onSet({ rows })}
          />

          <EditorPopoverChoiceRow
            label={"Density"}
            description={`Pixels a cell is drawn with on each side; the original icons have ${INVENTORY_ICON_GRID_SQUARE_BASE}`}
            options={DENSITY_OPTIONS}
            value={String(density)}
            onReset={density === DEFAULT_VISUAL_ICON_SETTINGS.density ? undefined : onDensityReset}
            resetLabel={`Reset to default: ${DEFAULT_VISUAL_ICON_SETTINGS.density}`}
            onChange={(chosen) => onSet({ density: Number(chosen) })}
          />

          <EditorPopoverSliderRow
            label={"Margin"}
            description={"The share of the picture kept empty along each edge"}
            value={settings.margin}
            {...VISUAL_ICON_LIMITS.margin}
            format={formatPercent}
            onChange={(margin) => onSet({ margin })}
          />
        </EditorPanelSection>

        <EditorPanelSection title={"Turn"}>
          <EditorPopoverSliderRow
            label={"Yaw"}
            value={settings.yaw}
            {...VISUAL_ICON_LIMITS.yaw}
            format={formatDegrees}
            onChange={(yaw) => onSet({ yaw })}
          />

          <EditorPopoverSliderRow
            label={"Pitch"}
            value={settings.pitch}
            {...VISUAL_ICON_LIMITS.pitch}
            format={formatDegrees}
            onChange={(pitch) => onSet({ pitch })}
          />

          <EditorPopoverSliderRow
            label={"Roll"}
            value={settings.roll}
            {...VISUAL_ICON_LIMITS.roll}
            format={formatDegrees}
            onChange={(roll) => onSet({ roll })}
          />

          <EditorPopoverSliderRow
            label={"Lens"}
            description={"How strong the perspective is; 0 draws without any"}
            value={settings.fieldOfView}
            {...VISUAL_ICON_LIMITS.fieldOfView}
            format={formatDegrees}
            onChange={(fieldOfView) => onSet({ fieldOfView })}
          />
        </EditorPanelSection>

        <EditorPanelSection title={"Look"}>
          <EditorPopoverChoiceRow
            label={"Preset"}
            description={"Every light and tone below at once; the dark metal one bleaches pale items"}
            options={PRESET_OPTIONS}
            value={preset}
            onReset={comparer.structural(look, DEFAULT_VISUAL_ICON_SETTINGS.look) ? undefined : onLookReset}
            resetLabel={`Reset to default: ${VISUAL_ICON_PRESETS[0].label}`}
            onChange={onPresetChange}
          />

          <EditorPopoverSliderRow
            label={"Contrast"}
            value={look.contrast}
            {...VISUAL_ICON_LIMITS.look.contrast}
            format={formatStrength}
            onChange={(contrast) => onSetLook({ contrast })}
          />

          <EditorPopoverSliderRow
            label={"Saturation"}
            value={look.saturation}
            {...VISUAL_ICON_LIMITS.look.saturation}
            format={formatStrength}
            onChange={(saturation) => onSetLook({ saturation })}
          />

          <EditorPopoverSliderRow
            label={"Reflections"}
            description={"How strongly metal and gloss mirror the light panels of a photo studio"}
            value={look.reflections}
            {...VISUAL_ICON_LIMITS.look.reflections}
            format={formatStrength}
            onChange={(reflections) => onSetLook({ reflections })}
          />

          <EditorPopoverSliderRow
            label={"Sharpness"}
            description={"How crisp the picture's detail is made once it is drawn; the live view does not show it"}
            value={look.sharpness}
            {...VISUAL_ICON_LIMITS.look.sharpness}
            format={formatStrength}
            onChange={(sharpness) => onSetLook({ sharpness })}
          />

          <EditorPopoverSliderRow
            label={"Bounce"}
            description={"How much light the model's surfaces throw onto each other"}
            value={look.bounce}
            {...VISUAL_ICON_LIMITS.look.bounce}
            format={formatStrength}
            onChange={(bounce) => onSetLook({ bounce })}
          />

          <EditorPopoverSliderRow
            label={"Occlusion"}
            description={"How dark creases and gaps get"}
            value={look.occlusionStrength}
            {...VISUAL_ICON_LIMITS.look.occlusionStrength}
            format={formatStrength}
            onChange={(occlusionStrength) => onSetLook({ occlusionStrength })}
          />

          <EditorPopoverSliderRow
            label={"Reach"}
            description={"How far from a surface others still darken it"}
            value={look.occlusionRadius}
            {...VISUAL_ICON_LIMITS.look.occlusionRadius}
            format={formatCentimetres}
            isDisabled={look.occlusionStrength === 0}
            onChange={(occlusionRadius) => onSetLook({ occlusionRadius })}
          />
        </EditorPanelSection>

        <VisualIconLightControls
          title={"Key light"}
          caption={"The main light, the only one casting shadows"}
          role={"key"}
          light={look.key}
          onChange={(key) => onSetLook({ key })}
        />

        <VisualIconLightControls
          title={"Rim light"}
          caption={"Draws the model's edge out of the background"}
          role={"rim"}
          light={look.rim}
          onChange={(rim) => onSetLook({ rim })}
        />

        <VisualIconLightControls
          title={"Fill light"}
          caption={"Lifts the shadows the key light leaves"}
          role={"fill"}
          light={look.fill}
          onChange={(fill) => onSetLook({ fill })}
        />

        <EditorPanelSection title={"Ambient"} caption={"Even light from every side"}>
          <EditorPopoverSliderRow
            label={"Strength"}
            value={look.ambientIntensity}
            {...VISUAL_ICON_LIMITS.look.ambientIntensity}
            format={formatStrength}
            onChange={(ambientIntensity) => onSetLook({ ambientIntensity })}
          />

          <VisualIconColorRow
            value={look.ambientColor}
            fallback={DEFAULT_VISUAL_ICON_SETTINGS.look.ambientColor}
            onChange={(ambientColor) => onSetLook({ ambientColor })}
          />
        </EditorPanelSection>
      </div>
    </SliderReferenceContext.Provider>
  );
}
