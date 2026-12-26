import { useInjection } from "@wirestate/react";
import { EditorPopoverGroup, EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { VolumeUpIcon } from "@xrf/ui/icons/volume-up";
import { ReactElement } from "react";

import { ILevelHelperOptions, LEVEL_HELPERS_OFF_REASON } from "@/core/level/lib/objects/level-helper-options";
import { LevelViewService } from "@/core/level/services/level-view";

/**
 * Toolbar popover that switches the level's sound, its categories and the emitter helpers.
 *
 * A muted sound keeps its schedule running, so it resumes where it would have been.
 */
export function LevelSoundAction({
  "data-testid": dataTestId = "level-sound-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);

  const { isSoundHeard, isMusicHeard, isAmbienceHeard, isWorldHeard } = viewService.options;
  const helpers: ILevelHelperOptions = viewService.helpers;

  return (
    <EditorPopoverGroup
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Sound"}
      description={isSoundHeard ? "Sound heard while this viewport listens" : "Sound off"}
      icon={<VolumeUpIcon />}
      isActive={isSoundHeard}
    >
      <EditorPopoverGroupSection
        label={"Sound"}
        description={"Plays the level as the game does, from the camera of the focused viewport"}
        isOn={isSoundHeard}
        onToggle={() => viewService.toggleOption("isSoundHeard")}
      />

      <EditorPopoverGroupSection
        label={"Music"}
        description={"The level's music tracks, picked by the hour"}
        isOn={isMusicHeard}
        onToggle={() => viewService.toggleOption("isMusicHeard")}
      />

      <EditorPopoverGroupSection
        label={"Ambience"}
        description={"Static sounds, the weather's channels, rain, thunder and ambient effects"}
        isOn={isAmbienceHeard}
        onToggle={() => viewService.toggleOption("isAmbienceHeard")}
      />

      <EditorPopoverGroupSection
        label={"World"}
        description={"Sounds at the world's objects: anomalies and campfires"}
        isOn={isWorldHeard}
        onToggle={() => viewService.toggleOption("isWorldHeard")}
      />

      <EditorPopoverGroupSection
        label={"Emitters"}
        description={
          helpers.isShown
            ? "Spheres out to each static and zone sound's minimum and maximum distance, the playing ones lit"
            : LEVEL_HELPERS_OFF_REASON
        }
        isOn={helpers.isEmitterShown}
        isDisabled={!helpers.isShown}
        onToggle={() => viewService.toggleSoundEmitters()}
      />
    </EditorPopoverGroup>
  );
}
