import { useInjection } from "@wirestate/react";
import { formatCount, formatNumber } from "@xrf/format";
import { LEVEL_MAP_SUPERSAMPLINGS, LevelMapPlan } from "@xrf/ipc/types/xrf-level-map-renderer";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { NumberField } from "@xrf/ui/form/number-field";
import { FormRow } from "@xrf/ui/form/row";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback } from "react";

import { LEVEL_CAPTURE_SETTLE_FRAMES } from "@/tools/level-viewer/lib/capture/level-capture";
import {
  ELevelMapArea,
  ELevelMapLook,
  ILevelMapParameters,
  ILevelMapRect,
  IPlannedLevelMap,
  LEVEL_MAP_LONG_SIDES,
} from "@/tools/level-viewer/lib/map/level-map-capture";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";
/**
 * Formats metres with at most one decimal.
 */
function formatMetres(value: number): string {
  return String(Math.round(value * 10) / 10);
}

interface ILevelViewerMapParametersProps extends BaseComponentProps {
  parameters: ILevelMapParameters;
}

/**
 * Parameters of a level map capture: area, height range, size, look, drawn content and tile quality.
 */
export function LevelViewerMapParameters({
  "data-testid": dataTestId = "level-viewer-map-parameters",
  id,
  className,
  parameters,
}: ILevelViewerMapParametersProps): ReactElement {
  const captureService: LevelViewerCaptureService = useInjection(LevelViewerCaptureService);
  const {
    area,
    rect,
    bottom,
    top,
    longSide,
    look,
    isSpawned,
    isWatered,
    isShadowed,
    isGrassed,
    supersampling,
    settleFrames,
  } = parameters;
  const planned: Nullable<IPlannedLevelMap> = captureService.planned.value;
  const plan: Nullable<LevelMapPlan> = planned?.plan ?? null;
  const isCustom: boolean = area === ELevelMapArea.CUSTOM;
  const areas: ReadonlyArray<IChoiceFormRowOption<ELevelMapArea>> = [
    { value: ELevelMapArea.LEVEL_MAP, label: "Level map", isDisabled: captureService.levelMapRect === null },
    { value: ELevelMapArea.LEVEL_GEOMETRY, label: "Level geometry" },
    { value: ELevelMapArea.CUSTOM, label: "Custom" },
  ];

  const onArea = useCallback((value: ELevelMapArea) => captureService.setArea(value), [captureService]);

  const onRect = useCallback(
    (key: keyof ILevelMapRect, value: number) =>
      captureService.setMapParameters({ area: ELevelMapArea.CUSTOM, rect: { ...rect, [key]: value } }),
    [captureService, rect]
  );

  const onMinX = useCallback((value: number) => onRect("minX", value), [onRect]);

  const onMinZ = useCallback((value: number) => onRect("minZ", value), [onRect]);

  const onMaxX = useCallback((value: number) => onRect("maxX", value), [onRect]);

  const onMaxZ = useCallback((value: number) => onRect("maxZ", value), [onRect]);

  const onBottom = useCallback((value: number) => captureService.setMapParameters({ bottom: value }), [captureService]);

  const onTop = useCallback((value: number) => captureService.setMapParameters({ top: value }), [captureService]);

  const onLongSide = useCallback(
    (value: string) => captureService.setMapParameters({ longSide: Number(value) }),
    [captureService]
  );

  const onLook = useCallback(
    (value: ELevelMapLook) =>
      // Spawned objects are drawn by default only in the view's own look, as the engine's map leaves them out.
      captureService.setMapParameters({ look: value, isSpawned: value === ELevelMapLook.CURRENT_VIEW }),
    [captureService]
  );

  const onSpawned = useCallback(
    (value: boolean) => captureService.setMapParameters({ isSpawned: value }),
    [captureService]
  );

  const onWatered = useCallback(
    (value: boolean) => captureService.setMapParameters({ isWatered: value }),
    [captureService]
  );

  const onShadowed = useCallback(
    (value: boolean) => captureService.setMapParameters({ isShadowed: value }),
    [captureService]
  );

  const onGrassed = useCallback(
    (value: boolean) => captureService.setMapParameters({ isGrassed: value }),
    [captureService]
  );

  const onSupersampling = useCallback(
    (value: string) => captureService.setMapParameters({ supersampling: Number(value) }),
    [captureService]
  );

  const onSettleFrames = useCallback(
    (value: string) => captureService.setMapParameters({ settleFrames: Number(value) }),
    [captureService]
  );

  const onFromView = useCallback(() => captureService.takeAreaFromView(), [captureService]);

  const onFromCamera = useCallback(() => captureService.takeTopFromCamera(), [captureService]);

  const onFullHeight = useCallback(() => captureService.resetHeights(), [captureService]);

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col gap-4", className)}>
      <ChoiceFormRow
        label={"Area"}
        description={
          "Level map is where the PDA lays the level's map; Level geometry the box every sector covers, as the engine " +
          "falls back to; Custom four numbers of your own."
        }
        options={areas}
        value={area}
        onChange={onArea}
      />

      <FormRow label={"Area, metres"} isGroup={true}>
        <div className={"grid grid-cols-4 gap-2"}>
          <NumberField
            format={formatMetres}
            label={"Least x"}
            value={rect.minX}
            isDisabled={!isCustom}
            onCommit={onMinX}
          />
          <NumberField
            format={formatMetres}
            label={"Least z"}
            value={rect.minZ}
            isDisabled={!isCustom}
            onCommit={onMinZ}
          />
          <NumberField
            format={formatMetres}
            label={"Most x"}
            value={rect.maxX}
            isDisabled={!isCustom}
            onCommit={onMaxX}
          />
          <NumberField
            format={formatMetres}
            label={"Most z"}
            value={rect.maxZ}
            isDisabled={!isCustom}
            onCommit={onMaxZ}
          />
        </div>
        <Button className={"self-start"} size={"small"} onClick={onFromView}>
          From current view
        </Button>
      </FormRow>

      <FormRow
        label={"Heights, metres"}
        description={"What stands below the bottom or above the top is cut away, as a floor of a building is drawn."}
        isGroup={true}
      >
        <div className={"grid grid-cols-4 gap-2"}>
          <NumberField format={formatMetres} label={"Bottom"} value={bottom} onCommit={onBottom} />
          <NumberField format={formatMetres} label={"Top"} value={top} onCommit={onTop} />
          <Button size={"small"} onClick={onFromCamera}>
            Top at camera
          </Button>
          <Button size={"small"} onClick={onFullHeight}>
            Full height
          </Button>
        </div>
      </FormRow>

      <ChoiceFormRow
        label={"Size"}
        options={LEVEL_MAP_LONG_SIDES.map((side: number) => ({ value: String(side), label: formatCount(side) }))}
        value={String(longSide)}
        onChange={onLongSide}
      />
      <Typography className={"text-text-secondary"} variant={"caption"}>
        {plan
          ? `${formatCount(plan.width)} × ${formatCount(plan.height)} pixels · ` +
            `${formatNumber(plan.metresPerPixel, 2)} m a pixel · ` +
            `${formatCount(plan.tiles)} ${plan.tiles === 1 ? "tile" : "tiles"}`
          : "—"}
      </Typography>

      <ChoiceFormRow
        label={"Look"}
        description={
          "Map draws the level as the engine's level map does: its map weather and static geometry. Current view " +
          "keeps the view's weather, time and lighting. Both leave out what the engine's map does: the sky, fog, " +
          "particles and, unless asked for below, the grass."
        }
        options={[
          { value: ELevelMapLook.MAP, label: "Map" },
          { value: ELevelMapLook.CURRENT_VIEW, label: "Current view" },
        ]}
        value={look}
        onChange={onLook}
      />
      <CheckboxFormRow label={"Spawned objects"} isChecked={isSpawned} onChange={onSpawned} />
      <CheckboxFormRow label={"Water"} isChecked={isWatered} onChange={onWatered} />
      <CheckboxFormRow label={"Shadows"} isChecked={isShadowed} onChange={onShadowed} />
      <CheckboxFormRow
        label={"Grass (experiment)"}
        description={
          "Planted over every tile alike, as far as its corners; the engine's map draws none, and the widest tiles " +
          "plant it thinner."
        }
        isChecked={isGrassed}
        onChange={onGrassed}
      />

      <ChoiceFormRow
        label={"Supersampling"}
        description={"Each tile drawn times over and reduced, which keeps wires and foliage from breaking up."}
        options={LEVEL_MAP_SUPERSAMPLINGS.map((times: number) => ({
          value: String(times),
          label: `${times}×`,
          isDisabled: planned !== null && !planned.supersamplings.includes(times),
        }))}
        value={String(supersampling ?? planned?.supersampling ?? "")}
        onChange={onSupersampling}
      />
      <ChoiceFormRow
        label={"Settle frames"}
        description={"Frames each tile is drawn before the one kept, for the temporal passes to converge."}
        options={LEVEL_CAPTURE_SETTLE_FRAMES.map((frames: number) => ({
          value: String(frames),
          label: String(frames),
        }))}
        value={String(settleFrames)}
        onChange={onSettleFrames}
      />
    </div>
  );
}
