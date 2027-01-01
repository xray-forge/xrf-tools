import { ABSENT_VALUE } from "@xrf/format";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { XrayMaterialDescriptor, XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { VisualSubmesh, VisualTextureDependency } from "@xrf/ipc/types/xrf-visual";
import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IVisualBumpStatus } from "@/core/visuals/lib/visual-bump";
import { IVisualTextureStatus } from "@/core/visuals/lib/visual-texture";

import { VisualSubmeshMaterial } from "./VisualSubmeshMaterial";
import { VisualSubmeshSurface } from "./VisualSubmeshSurface";
import { VisualSubmeshTexture } from "./VisualSubmeshTexture";

interface IVisualSubmeshSectionProps extends BaseComponentProps {
  submesh: VisualSubmesh;
  /** Resolved texture reference of the submesh, absent when it declares no texture. */
  texture?: Nullable<VisualTextureDependency>;
  /** Upload status of the texture. */
  status?: Nullable<IVisualTextureStatus>;
  /** Upload status of the bump pair, absent when the material has none. */
  bumpStatus?: Nullable<IVisualBumpStatus>;
  /** Descriptors of the model's textures, keyed by logical path. */
  textures?: Record<string, AssetTextureDescriptor>;
  /** Materials of the model, keyed by the texture reference as the mesh declares it. */
  materials?: Record<string, XrayMaterialDescriptor>;
  /** Surface that the submesh's shader resolves to. */
  surface?: Nullable<XraySurfaceDescriptor>;
}

/**
 * Panel section of one submesh: its shader, texture, material and geometry, or the reason it has no geometry.
 */
export function VisualSubmeshSection({
  "data-testid": dataTestId = "visual-submesh-section",
  id,
  className,
  submesh,
  texture = null,
  status = null,
  bumpStatus = null,
  textures,
  materials,
  surface = null,
}: IVisualSubmeshSectionProps): ReactElement {
  const { content } = submesh;

  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={
        <div className={"flex items-center gap-1.5"}>
          <span className={"min-w-0 break-all"}>{submesh.textureName ?? `Submesh ${submesh.index}`}</span>

          {content.kind === "skipped" ? (
            <Chip size={"small"} color={"warning"} variant={"outlined"} label={content.cause} />
          ) : null}
        </div>
      }
    >
      <EditorPanelProperty label={"Shader"} value={submesh.shaderName ?? ABSENT_VALUE} isMonospace />

      <VisualSubmeshSurface surface={surface} />

      <EditorPanelProperty label={"Type"} value={submesh.modelTypeLabel} />

      <VisualSubmeshTexture texture={texture} status={status} textures={textures} />

      <VisualSubmeshMaterial material={texture ? (materials?.[texture.reference] ?? null) : null} status={bumpStatus} />

      {content.kind === "packed" ? (
        <>
          <EditorPanelProperty label={"Vertices"} value={content.geometry.vertexCount} />

          <EditorPanelProperty
            label={"Triangles"}
            value={`${content.geometry.detailLevels[0].count / 3} of ${content.geometry.indexCount / 3}`}
          />

          {content.geometry.detailLevels.length > 1 ? (
            <EditorPanelProperty label={"Detail levels"} value={content.geometry.detailLevels.length} />
          ) : null}
        </>
      ) : (
        <EditorPanelProperty label={"Reason"} value={content.reason} />
      )}
    </EditorPanelSection>
  );
}
