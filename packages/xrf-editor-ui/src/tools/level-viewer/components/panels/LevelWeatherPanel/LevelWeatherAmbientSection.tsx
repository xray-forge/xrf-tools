import { WorldAmbientReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorPanelProperty, EditorPanelSection, EditorPanelSectionEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { PlayArrowIcon } from "@xrf/ui/icons/play-arrow";
import { ReactElement } from "react";

/**
 * Formats a duration in whole seconds, rounded up.
 *
 * @param milliseconds - Duration in real milliseconds.
 * @returns The formatted seconds.
 */
function formatWholeSecondsOf(milliseconds: number): string {
  return `${Math.ceil(milliseconds / 1000)} s`;
}

/**
 * Describes when the next ambient effect may start.
 *
 * @param wait - Real milliseconds until the next may start.
 * @param isPlaying - Whether an effect plays now, which must end first.
 * @returns The remaining wait, or that the next starts once the current one ends, or now.
 */
function toNext(wait: number, isPlaying: boolean): string {
  if (wait > 0) {
    return `In ${formatWholeSecondsOf(wait)}`;
  }

  return isPlaying ? "Once this one is gone" : "Now";
}

interface ILevelWeatherAmbientSectionProps extends BaseComponentProps {
  /** Ambient effects near the camera, or null while no weather plays or the particles are unread. */
  ambient: Nullable<WorldAmbientReport>;
  /** Whether the view plays ambient effects. */
  isPlayed: boolean;
  onPlay: () => void;
}

/**
 * The weather's ambient effect near the camera and the wait for the next, with a button to play one now.
 */
export function LevelWeatherAmbientSection({
  "data-testid": dataTestId = "level-weather-ambient-section",
  id,
  className,
  ambient,
  isPlayed,
  onPlay,
}: ILevelWeatherAmbientSectionProps): ReactElement {
  if (!isPlayed || !ambient) {
    return (
      <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Ambient effects"}>
        <EditorPanelSectionEmpty
          label={
            isPlayed
              ? "None until the weather plays and the level's particles are read."
              : "Switched off in the Particles menu."
          }
        />
      </EditorPanelSection>
    );
  }

  const { effect, isIndoors, wait } = ambient;
  const remaining: number = effect?.remaining ?? 0;

  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Ambient effects"}
      actions={
        <EditorIconAction
          label={"Play one now"}
          description={isIndoors ? "None start while the camera is indoors" : "Starts one near the camera at once"}
          icon={<PlayArrowIcon />}
          isDisabled={isIndoors}
          onClick={onPlay}
        />
      }
    >
      <EditorPanelProperty label={"Playing"} value={effect ? `${effect.name}, ${effect.particles}` : "Nothing"} />
      {effect ? (
        <EditorPanelProperty label={"Left"} value={remaining > 0 ? formatWholeSecondsOf(remaining) : "Dying out"} />
      ) : null}
      <EditorPanelProperty label={"Next"} value={toNext(wait, effect !== null)} />
      <EditorPanelProperty label={"Camera"} value={isIndoors ? "Indoors, none start" : "Outdoors"} />
    </EditorPanelSection>
  );
}
