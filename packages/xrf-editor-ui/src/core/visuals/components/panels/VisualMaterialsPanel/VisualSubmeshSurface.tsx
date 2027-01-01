import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import {
  describeSurfaceDeclaration,
  describeSurfaceDraw,
  describeSurfaceOutcome,
  describeSurfaceShading,
  IMaterialStateDescriptor,
} from "@/core/materials/lib";

interface IVisualSubmeshSurfaceProps extends BaseComponentProps {
  /** Surface resolved for the submesh's shader, or null when it declares none. */
  surface: Nullable<XraySurfaceDescriptor>;
}

/**
 * Surface rows of a submesh: whether its texture's alpha is read, and how the renderer uses it.
 */
export function VisualSubmeshSurface({
  "data-testid": dataTestId,
  id,
  className,
  surface,
}: IVisualSubmeshSurfaceProps): Nullable<ReactElement> {
  if (!surface) {
    return null;
  }

  const outcome: IMaterialStateDescriptor = describeSurfaceOutcome(surface);
  const draw: Nullable<string> = describeSurfaceDraw(surface.draw);
  const shading: Nullable<string> = describeSurfaceShading(surface);

  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <EditorPanelProperty
        label={"Alpha"}
        value={<Chip size={"small"} color={outcome.color} variant={"outlined"} label={outcome.label} />}
      />

      {draw ? <EditorPanelProperty label={"Drawn"} value={draw} /> : null}

      <EditorPanelProperty
        label={"Defined by"}
        value={describeSurfaceDeclaration(surface.declaration, surface.library)}
      />

      {shading ? <EditorPanelProperty label={"Sorting"} value={shading} /> : null}
    </div>
  );
}
