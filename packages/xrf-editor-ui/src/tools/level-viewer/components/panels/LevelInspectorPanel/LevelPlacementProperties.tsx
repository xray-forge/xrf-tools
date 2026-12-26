import {
  ELevelPlacementDetails,
  LevelObjectLight,
  LevelObjectPlacement,
  LevelObjectShape,
} from "@xrf/ipc/types/xrf-level-presentation";
import { assertExhaustive, Nullable } from "@xrf/types";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { ReactElement } from "react";

import {
  describeLevelColor,
  describeLevelShape,
  describeLevelSoundWindow,
} from "@/tools/level-viewer/lib/outliner/level-object-describe";

interface ILevelPlacementPropertiesProps {
  /** Placement from the level's companion file, or null for other objects. */
  placement: Nullable<LevelObjectPlacement>;
  /** Static light from the level bundle, or null for other objects. */
  light: Nullable<LevelObjectLight>;
}

/**
 * Formats a number with at most two decimals; null reads as zero.
 */
function formatNumber(value: Nullable<number>): string {
  return String(Number((value ?? 0).toFixed(2)));
}

/**
 * Inspector rows of a placement, with its shapes, or of a static light; nothing for other objects.
 */
export function LevelPlacementProperties({ placement, light }: ILevelPlacementPropertiesProps): ReactElement {
  return (
    <>
      {placement ? <LevelPlacementDetailsProperties placement={placement} /> : null}

      {placement?.shapes.length ? (
        <EditorPanelProperty
          label={"Shapes"}
          value={placement.shapes.map((shape: LevelObjectShape) => describeLevelShape(shape)).join("\n")}
          isMonospace
        />
      ) : null}

      {light ? (
        <>
          <EditorPanelProperty label={"Lit as"} value={light.isSpot ? "Point, authored as a spot" : "Point"} />
          <EditorPanelProperty label={"Colour"} value={describeLevelColor(light.color)} isMonospace />
          <EditorPanelProperty label={"Range"} value={`${formatNumber(light.range)} m`} />
        </>
      ) : null}
    </>
  );
}

function LevelPlacementDetailsProperties({ placement }: { placement: LevelObjectPlacement }): ReactElement {
  const { details } = placement;

  switch (details.kind) {
    case ELevelPlacementDetails.PARTICLES:
      return <EditorPanelProperty label={"Effect"} value={details.effect} isMonospace />;

    case ELevelPlacementDetails.SOUND:
      return (
        <>
          <EditorPanelProperty label={"Sound"} value={details.sound} isMonospace />
          <EditorPanelProperty label={"Volume"} value={formatNumber(details.volume)} />
          <EditorPanelProperty label={"Frequency"} value={formatNumber(details.frequency)} />
          <EditorPanelProperty label={"Plays"} value={describeLevelSoundWindow(details.active, "active")} />
          <EditorPanelProperty label={"Each play"} value={describeLevelSoundWindow(details.play, "play")} />
          <EditorPanelProperty label={"Pause"} value={describeLevelSoundWindow(details.pause, "pause")} />
        </>
      );

    case ELevelPlacementDetails.SOUND_ENVIRONMENT:
      return (
        <>
          <EditorPanelProperty label={"Outside"} value={details.outer} />
          <EditorPanelProperty label={"Inside"} value={details.inner} />
        </>
      );

    case ELevelPlacementDetails.FOG_VOLUME:
      return (
        <>
          <EditorPanelProperty label={"Profile"} value={details.profile} isMonospace />
          <EditorPanelProperty label={"Obstacles"} value={details.obstacles} />
        </>
      );

    case ELevelPlacementDetails.ENV_MODIFIER:
      return (
        <>
          <EditorPanelProperty label={"Power"} value={formatNumber(details.power)} />
          <EditorPanelProperty
            label={"Moves"}
            value={details.affects.length ? details.affects.join(", ") : "Nothing"}
          />
          <EditorPanelProperty label={"Far plane"} value={`${formatNumber(details.farPlane)} m`} />
          <EditorPanelProperty label={"Fog colour"} value={describeLevelColor(details.fogColor)} isMonospace />
          <EditorPanelProperty label={"Fog density"} value={formatNumber(details.fogDensity)} />
          <EditorPanelProperty label={"Ambient"} value={describeLevelColor(details.ambient)} isMonospace />
          <EditorPanelProperty label={"Sky"} value={describeLevelColor(details.skyColor)} isMonospace />
          <EditorPanelProperty label={"Hemisphere"} value={describeLevelColor(details.hemiColor)} isMonospace />
        </>
      );

    case ELevelPlacementDetails.RESPAWN_POINT:
      return (
        <>
          <EditorPanelProperty label={"Respawns"} value={details.role} />
          <EditorPanelProperty label={"Team"} value={details.team} />
          <EditorPanelProperty label={"Game types"} value={`0x${details.gameTypes.toString(16)}`} isMonospace />
          <EditorPanelProperty label={"Profile"} value={details.profile || "None"} isMonospace />
        </>
      );

    default:
      return assertExhaustive(details);
  }
}
