import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import {
  describeLevelSurfaceGeometry,
  describeLevelSurfaceSpan,
  ILevelSurfaceGeometry,
} from "@/core/level/lib/surface/level-surface-geometry";
import { describeLevelSurface, ILevelSurfaceSummary } from "@/core/level/lib/surface/level-surface-summary";
import { describeLevelSurfaceTexture, ILevelSurfaceTexture } from "@/core/level/lib/surface/level-surface-texture";
import {
  describeSurfaceDeclaration,
  describeSurfaceDraw,
  describeSurfaceOutcome,
  IMaterialStateDescriptor,
} from "@/core/materials/lib";
import { describeLevelSurfacePass } from "@/tools/level-viewer/lib/surface/level-surface-pass";

interface ILevelSurfaceDetailsProps extends BaseComponentProps {
  summary: ILevelSurfaceSummary;
  /** Outcome of each texture the entry names, which can differ from the requested texture. */
  textures: ReadonlyArray<ILevelSurfaceTexture>;
  /** Geometry the entry draws across the resident sectors. */
  geometry: ILevelSurfaceGeometry;
  /** Text shown instead of the count while the renderer has not measured it; null once it has. */
  unmeasured?: Nullable<string>;
}

/**
 * Details of the shader table entry selected in the Surfaces panel: its draw state, textures, geometry and source.
 */
export function LevelSurfaceDetails({
  "data-testid": dataTestId = "level-surface-details",
  id,
  className,
  summary,
  textures,
  geometry,
  unmeasured = null,
}: ILevelSurfaceDetailsProps): ReactElement {
  const { descriptor } = summary;
  const outcome: IMaterialStateDescriptor = describeSurfaceOutcome(descriptor);
  const draw: Nullable<string> = describeSurfaceDraw(descriptor.draw);

  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={`${summary.shaderId} · ${describeLevelSurface(summary)}`}
    >
      <EditorPanelProperty
        label={"Drawn as"}
        value={<Chip size={"small"} color={outcome.color} variant={"outlined"} label={outcome.label} />}
      />

      {draw ? <EditorPanelProperty label={"Which is"} value={draw} /> : null}

      <EditorPanelProperty label={"Drawn in"} value={describeLevelSurfacePass(descriptor)} />

      {textures.length ? (
        <EditorPanelProperty
          label={"Dresses with"}
          value={textures.map((it: ILevelSurfaceTexture) => (
            <div key={it.reference}>{describeLevelSurfaceTexture(it)}</div>
          ))}
        />
      ) : null}

      <EditorPanelProperty label={"Draws"} value={unmeasured ?? describeLevelSurfaceGeometry(geometry)} />

      {geometry.drawables ? (
        <EditorPanelProperty label={"Over"} value={describeLevelSurfaceSpan(geometry.span)} />
      ) : null}

      {geometry.drawables ? (
        <EditorPanelProperty label={"Narrowest draw"} value={describeLevelSurfaceSpan(geometry.narrowest)} />
      ) : null}

      <EditorPanelProperty
        label={"Read from"}
        value={describeSurfaceDeclaration(descriptor.declaration, descriptor.library)}
      />

      {descriptor.detail ? (
        <EditorPanelProperty
          label={"Detail"}
          value={`${descriptor.detail.reference} × ${(descriptor.detail.scale ?? 1).toFixed(1)}`}
        />
      ) : null}
    </EditorPanelSection>
  );
}
