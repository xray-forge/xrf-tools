import { AsyncState } from "@xrf/async";
import { LevelObject, LevelObjectShape } from "@xrf/ipc/types/xrf-level-presentation";
import { LevelSpawnObjectDetails } from "@xrf/ipc/types/xrf-level-source";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { CenterFocusStrongIcon } from "@xrf/ui/icons/center-focus-strong";
import { ReactElement } from "react";

import { formatLevelPoint } from "@/core/level/lib/camera/level-camera";
import { getLevelObjectKind } from "@/core/level/lib/objects/level-object-kinds";
import { toLevelObjectPosition } from "@/core/level/lib/objects/level-object-sphere";
import { describeLevelRestriction, describeLevelShape } from "@/tools/level-viewer/lib/outliner/level-object-describe";
import { describeLevelSpawnRelease } from "@/tools/level-viewer/lib/spawn/level-spawn-release";

import { LevelPlacementProperties } from "./LevelPlacementProperties";

interface ILevelObjectDetailsProps extends BaseComponentProps {
  object: LevelObject;
  /** Name of the visual it is drawn with, or empty for none. */
  visual: string;
  /** Details of a spawned object that the listing leaves out, read on selection. */
  details: AsyncState<LevelSpawnObjectDetails>;
  /** Number of other selected objects. */
  others: number;
  /** Names of the points a patrol point links to; empty for other objects. */
  leads: ReadonlyArray<string>;
  onGoTo: () => void;
}

/**
 * Inspector section of one level object: its kind, position and the properties of that kind.
 */
export function LevelObjectDetails({
  "data-testid": dataTestId = "level-object-details",
  id,
  className,
  object,
  visual,
  details,
  others,
  leads,
  onGoTo,
}: ILevelObjectDetailsProps): ReactElement {
  const read: Nullable<LevelSpawnObjectDetails> = details.value;
  const { patrol, patrolPoint, spawn, volume } = object;

  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={object.name}
      caption={
        others
          ? `${getLevelObjectKind(object.kind).label}, ${others} more selected`
          : getLevelObjectKind(object.kind).label
      }
      actions={
        <EditorIconAction
          label={others ? "Frame selection" : "Go to"}
          description={others ? "Stands the camera to frame every object selected" : "Stands the camera at the object"}
          icon={<CenterFocusStrongIcon />}
          onClick={onGoTo}
        />
      }
    >
      <EditorPanelProperty label={"Position"} value={formatLevelPoint(toLevelObjectPosition(object.transform))} />

      {spawn ? (
        <>
          <EditorPanelProperty label={"Section"} value={spawn.section} isMonospace />
          <EditorPanelProperty label={"Class"} value={spawn.clsid} isMonospace />
          {visual ? <EditorPanelProperty label={"Visual"} value={visual} isMonospace /> : null}
          <EditorPanelProperty label={"Story id"} value={spawn.storyId ?? "None"} />
          <EditorPanelProperty
            label={"New game"}
            value={spawn.release ? describeLevelSpawnRelease(spawn.release) : "Kept"}
          />
        </>
      ) : null}

      {volume ? (
        <>
          <EditorPanelProperty label={"Restricts"} value={describeLevelRestriction(volume.restriction)} />
          {volume.destination ? <EditorPanelProperty label={"Leads to"} value={volume.destination.level} /> : null}
          <EditorPanelProperty
            label={"Shapes"}
            value={
              volume.shapes.length
                ? volume.shapes.map((shape: LevelObjectShape) => describeLevelShape(shape)).join("\n")
                : "None"
            }
            isMonospace
          />
        </>
      ) : null}

      {patrol ? (
        <>
          <EditorPanelProperty label={"Points"} value={patrol.points.length} />
          <EditorPanelProperty label={"Links"} value={patrol.links.length} />
        </>
      ) : null}

      <LevelPlacementProperties placement={object.placement} light={object.light} />

      {patrolPoint ? (
        <>
          <EditorPanelProperty label={"Flags"} value={patrolPoint.flags} />
          <EditorPanelProperty label={"Level vertex"} value={patrolPoint.levelVertex} />
          <EditorPanelProperty label={"Game vertex"} value={patrolPoint.gameVertex} />
          <EditorPanelProperty label={"Leads to"} value={leads.length ? leads.join("\n") : "Nowhere"} isMonospace />
        </>
      ) : null}

      {spawn ? (
        read ? (
          <>
            <EditorPanelProperty label={"Spawn id"} value={read.spawnId} />
            <EditorPanelProperty label={"Game vertex"} value={read.gameVertexId ?? "None"} />
            <EditorPanelProperty label={"Level vertex"} value={read.levelVertexId ?? "None"} />
            <EditorPanelProperty label={"Custom data"} value={read.customData.trim() || "None"} isMonospace />
          </>
        ) : (
          <EditorPanelProperty
            label={"Custom data"}
            value={details.isFailed ? (details.error?.message ?? "Unreadable") : "Reading"}
          />
        )
      ) : null}
    </EditorPanelSection>
  );
}
