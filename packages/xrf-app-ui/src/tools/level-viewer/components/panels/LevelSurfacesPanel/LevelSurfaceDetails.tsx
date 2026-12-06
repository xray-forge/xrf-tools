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
  /** What the renderer got for each texture the entry names, which is not always what the entry asked for. */
  textures: ReadonlyArray<ILevelSurfaceTexture>;
  /** How much the entry draws across the resident sectors, which is the shape its shader cannot say. */
  geometry: ILevelSurfaceGeometry;
  /** Why the renderer has not said how much the entry draws, in place of the count; null once it has. */
  unmeasured?: Nullable<string>;
}

/**
 * The shader table entry chosen in the Surfaces panel: what it names, what it is drawn as, and what answered for it.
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
