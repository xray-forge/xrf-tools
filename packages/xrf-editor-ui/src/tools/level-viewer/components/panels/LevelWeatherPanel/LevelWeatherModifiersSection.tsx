import { EditorPanelProperty, EditorPanelSection, EditorPanelSectionEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

interface ILevelWeatherModifiersSectionProps extends BaseComponentProps {
  /** Number of volumes in the level's `level.env_mod`. */
  count: number;
  /** Number of volumes that affect the camera now. */
  reaching: number;
}

/**
 * The level's weather modifier volumes, which change the fog, view distance and colours around the camera.
 */
export function LevelWeatherModifiersSection({
  "data-testid": dataTestId = "level-weather-modifiers-section",
  id,
  className,
  count,
  reaching,
}: ILevelWeatherModifiersSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Level overrides"}>
      {count ? (
        <>
          <EditorPanelProperty label={"Volumes"} value={count} />
          <EditorPanelProperty label={"Around the camera"} value={reaching} />
        </>
      ) : (
        <EditorPanelSectionEmpty label={"The level has no level.env_mod."} />
      )}
    </EditorPanelSection>
  );
}
