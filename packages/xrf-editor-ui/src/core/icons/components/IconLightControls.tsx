import { formatDegrees, formatNumber } from "@xrf/format";
import { usePartialChange } from "@xrf/react/partial-change";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IconColorRow } from "@/core/icons/components/IconColorRow";
import { ICON_LIMITS, TIconLight, TIconLightRole } from "@/core/icons/lib/icon-settings";

interface IIconLightControlsProps extends BaseComponentProps {
  title: string;
  /** Purpose of this light. */
  caption: string;
  /** Role of the light in the look. */
  role: TIconLightRole;
  light: TIconLight;
  /** Light its colour resets to. */
  fallback: TIconLight;
  onChange: (light: TIconLight) => void;
}

/**
 * Controls of one icon light: its strength, position around the picture and colour.
 */
export function IconLightControls({
  "data-testid": dataTestId = "icon-light-controls",
  id,
  className,
  title,
  caption,
  role,
  light,
  fallback,
  onChange,
}: IIconLightControlsProps): ReactElement {
  const onSet = usePartialChange(light, onChange);

  const limits = ICON_LIMITS.look[role];
  const isOff: boolean = light.intensity === 0;

  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={title} caption={caption}>
      <EditorPopoverSliderRow
        label={"Strength"}
        value={light.intensity}
        {...limits.intensity}
        format={(value: number) => formatNumber(value, 1)}
        onChange={(intensity) => onSet({ intensity })}
      />

      <EditorPopoverSliderRow
        label={"Angle"}
        description={"Around the picture: 0 its right, 90 its top"}
        value={light.angle}
        {...limits.angle}
        format={formatDegrees}
        isDisabled={isOff}
        onChange={(angle) => onSet({ angle })}
      />

      <EditorPopoverSliderRow
        label={"Elevation"}
        description={"Towards the viewer: 90 from the eye, below 0 from behind the model"}
        value={light.elevation}
        {...limits.elevation}
        format={formatDegrees}
        isDisabled={isOff}
        onChange={(elevation) => onSet({ elevation })}
      />

      <IconColorRow value={light.color} fallback={fallback.color} onChange={(color) => onSet({ color })} />
    </EditorPanelSection>
  );
}
