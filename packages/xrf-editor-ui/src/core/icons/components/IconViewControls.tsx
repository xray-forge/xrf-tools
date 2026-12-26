import { formatDegrees, formatPercent } from "@xrf/format";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ICON_LIMITS, TIconView } from "@/core/icons/lib/icon-settings";

interface IIconViewControlsProps extends BaseComponentProps {
  settings: TIconView;
  onChange: (change: Partial<TIconView>) => void;
}

/**
 * Controls of how an icon's model is turned towards the viewer and how it fills the picture.
 */
export function IconViewControls({
  "data-testid": dataTestId = "icon-view-controls",
  id,
  className,
  settings,
  onChange,
}: IIconViewControlsProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Turn"}>
      <EditorPopoverSliderRow
        label={"Yaw"}
        value={settings.yaw}
        {...ICON_LIMITS.yaw}
        format={formatDegrees}
        onChange={(yaw) => onChange({ yaw })}
      />

      <EditorPopoverSliderRow
        label={"Pitch"}
        value={settings.pitch}
        {...ICON_LIMITS.pitch}
        format={formatDegrees}
        onChange={(pitch) => onChange({ pitch })}
      />

      <EditorPopoverSliderRow
        label={"Roll"}
        value={settings.roll}
        {...ICON_LIMITS.roll}
        format={formatDegrees}
        onChange={(roll) => onChange({ roll })}
      />

      <EditorPopoverSliderRow
        label={"Lens"}
        description={"How strong the perspective is; 0 draws without any"}
        value={settings.fieldOfView}
        {...ICON_LIMITS.fieldOfView}
        format={formatDegrees}
        onChange={(fieldOfView) => onChange({ fieldOfView })}
      />

      <EditorPopoverSliderRow
        label={"Margin"}
        description={"The share of the picture kept empty along each edge"}
        value={settings.margin}
        {...ICON_LIMITS.margin}
        format={formatPercent}
        onChange={(margin) => onChange({ margin })}
      />
    </EditorPanelSection>
  );
}
