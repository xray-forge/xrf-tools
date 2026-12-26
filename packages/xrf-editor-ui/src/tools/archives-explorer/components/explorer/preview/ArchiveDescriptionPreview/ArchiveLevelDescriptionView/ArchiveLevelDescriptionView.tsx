import {
  ArchiveDescribeScope,
  ArchiveLevelDescription,
  ArchiveLevelSurface,
  EArchiveLevelEntry,
} from "@xrf/ipc/types/xrf-editor-archives";
import { filterByName } from "@xrf/search";
import { EditorFilterInput } from "@xrf/ui/editor/filter-input";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReadingColumn } from "@xrf/ui/layout/reading-column";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useMemo, useState } from "react";

import { ArchiveDescriptionReference } from "../ArchiveDescriptionReference";
import { ArchiveLevelSurfaceRow } from "./ArchiveLevelSurfaceRow";

interface IArchiveLevelDescriptionViewProps extends BaseComponentProps {
  description: ArchiveLevelDescription;
  scope: ArchiveDescribeScope;
}

/**
 * Description of a compiled level: its shader table and the names it uses.
 */
export function ArchiveLevelDescriptionView({
  "data-testid": dataTestId = "archive-level-description-view",
  id,
  className,
  description,
  scope,
}: IArchiveLevelDescriptionViewProps): ReactElement {
  const [filter, setFilter] = useState<string>("");

  const { bundle, surfaces } = description;

  const matched: Array<ArchiveLevelSurface> = useMemo(
    () =>
      filterByName(surfaces, filter, (surface: ArchiveLevelSurface) => {
        switch (surface.entry.kind) {
          case EArchiveLevelEntry.DRAWN:
            return `${surface.entry.shader.name} ${surface.entry.textures.map((texture) => texture.name).join(" ")}`;
          case EArchiveLevelEntry.UNUSABLE:
            return surface.entry.raw;
          default:
            return "";
        }
      }),
    [filter, surfaces]
  );

  return (
    <ReadingColumn data-testid={dataTestId} id={id} className={className}>
      <EditorPanelSection title={"Bundle"}>
        <EditorPanelProperty
          isInline
          label={"Surfaces"}
          value={`${bundle.surfaces}`}
          caption={
            bundle.hasShaderTable
              ? "Rows of the shader table, which a face names by position"
              : "No shader table; the renderer refuses a bundle built without one"
          }
        />

        <EditorPanelProperty
          isInline
          label={"Shaders"}
          value={`${bundle.shaders}`}
          caption={
            bundle.undefinedShaders
              ? `${bundle.undefinedShaders} not defined by the library beside it`
              : "Distinct blender names the surfaces draw with"
          }
        />

        <EditorPanelProperty
          isInline
          label={"Textures"}
          value={`${bundle.textures}`}
          caption={
            bundle.absentTextures ? `${bundle.absentTextures} not held by what is open` : "All held by what is open"
          }
        />

        {bundle.library ? (
          <ArchiveDescriptionReference label={"Shader library"} reference={bundle.library} scope={scope} />
        ) : (
          <EditorPanelProperty
            isInline
            label={"Shader library"}
            value={"Not open"}
            caption={"Shader names are carried unasked; open the tree holding shaders.xr to resolve them"}
          />
        )}

        <EditorPanelProperty
          isInline
          label={"Built by"}
          value={`xrLC ${bundle.xrlcVersion}`}
          caption={`Quality ${bundle.xrlcQuality}`}
        />
      </EditorPanelSection>

      <EditorPanelSection
        title={filter.trim() ? `Surfaces (${matched.length} of ${surfaces.length})` : `Surfaces (${surfaces.length})`}
        caption={"In table order, which is the order a face addresses them in"}
      >
        <EditorFilterInput
          className={"mb-2"}
          ariaLabel={"Filter by shader or texture"}
          query={filter}
          placeholder={"Filter by shader or texture"}
          onQueryChange={setFilter}
        />

        {matched.length ? (
          matched.map((surface: ArchiveLevelSurface) => (
            <ArchiveLevelSurfaceRow key={surface.index} surface={surface} scope={scope} />
          ))
        ) : (
          <Typography className={"text-text-disabled"} variant={"body2"}>
            No surface of this level names that.
          </Typography>
        )}
      </EditorPanelSection>
    </ReadingColumn>
  );
}
