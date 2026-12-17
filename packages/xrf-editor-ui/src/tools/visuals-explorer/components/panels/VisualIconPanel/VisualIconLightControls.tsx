import { formatDegrees, formatNumber } from "@xrf/format";
import { usePartialChange } from "@xrf/react/partial-change";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import {
  DEFAULT_VISUAL_ICON_SETTINGS,
  TVisualIconLight,
  TVisualIconLightRole,
  VISUAL_ICON_LIMITS,
} from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

import { VisualIconColorRow } from "./VisualIconColorRow";

interface IVisualIconLightControlsProps extends BaseComponentProps {
  title: string;
  /** What this light is for. */
  caption: string;
  /** Which of the look's lights it is. */
  role: TVisualIconLightRole;
  light: TVisualIconLight;
  onChange: (light: TVisualIconLight) => void;
}

/**
 * One light of an icon: how strong it is, where it stands about the picture, and its colour.
 */
export function VisualIconLightControls({
  "data-testid": dataTestId = "visual-icon-light-controls",
  id,
  className,
  title,
  caption,
  role,
  light,
  onChange,
}: IVisualIconLightControlsProps): ReactElement {
  const onSet = usePartialChange(light, onChange);

  const limits = VISUAL_ICON_LIMITS.look[role];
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

      <VisualIconColorRow
        value={light.color}
        fallback={DEFAULT_VISUAL_ICON_SETTINGS.look[role].color}
        onChange={(color) => onSet({ color })}
      />
    </EditorPanelSection>
  );
}
