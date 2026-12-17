import { ICON_DENSITIES } from "@xrf/ipc/types/xrf-icon-renderer";
import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { usePartialChange } from "@xrf/react/partial-change";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverChoiceRow, EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback } from "react";

import { IconLookControls } from "@/core/icons/components/IconLookControls";
import { IconSettingsReference } from "@/core/icons/components/IconSettingsReference";
import { IconViewControls } from "@/core/icons/components/IconViewControls";
import { TIconLook } from "@/core/icons/lib/icon-settings";
import { IVisualIconSettings, VISUAL_ICON_SIZE_LIMITS } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

import { VisualIconAddons } from "./VisualIconAddons";

const DENSITY_OPTIONS = ICON_DENSITIES.map((density: number) => ({
  label: String(density),
  value: String(density),
}));

interface IVisualIconControlsProps extends BaseComponentProps {
  settings: IVisualIconSettings;
  /** What each value is marked by and goes back to. */
  defaults: IVisualIconSettings;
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
  defaults,
  onChange,
}: IVisualIconControlsProps): ReactElement {
  const { density } = settings;

  const onSet = usePartialChange(settings, onChange);
  const onLookChange = useCallback((look: TIconLook) => onSet({ look }), [onSet]);
  const onDensityReset = useCallback(() => onSet({ density: defaults.density }), [defaults, onSet]);

  return (
    <IconSettingsReference defaults={defaults}>
      <div data-testid={dataTestId} id={id} className={className}>
        <VisualIconAddons />

        <EditorPanelSection title={"Size"}>
          <EditorPopoverSliderRow
            label={"Cells wide"}
            value={settings.columns}
            {...VISUAL_ICON_SIZE_LIMITS.columns}
            format={String}
            onChange={(columns) => onSet({ columns })}
          />

          <EditorPopoverSliderRow
            label={"Cells high"}
            value={settings.rows}
            {...VISUAL_ICON_SIZE_LIMITS.rows}
            format={String}
            onChange={(rows) => onSet({ rows })}
          />

          <EditorPopoverChoiceRow
            label={"Density"}
            description={`Pixels a cell is drawn with on each side; the original icons have ${VANILLA_ICON_CELL_SIZE}`}
            options={DENSITY_OPTIONS}
            value={String(density)}
            onReset={density === defaults.density ? undefined : onDensityReset}
            resetLabel={`Reset to default: ${defaults.density}`}
            onChange={(chosen) => onSet({ density: Number(chosen) })}
          />
        </EditorPanelSection>

        <IconViewControls settings={settings} onChange={onSet} />

        <IconLookControls look={settings.look} defaults={defaults.look} onChange={onLookChange} />
      </div>
    </IconSettingsReference>
  );
}
