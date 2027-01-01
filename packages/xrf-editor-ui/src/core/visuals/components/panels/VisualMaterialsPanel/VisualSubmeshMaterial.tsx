import { XrayMaterialDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import {
  describeBumpDeclaration,
  describeBumpInput,
  describeBumpOutcome,
  describeBumpShading,
  describeDetail,
  describeVirtualHeight,
  IMaterialStateDescriptor,
} from "@/core/materials/lib";
import { IVisualBumpStatus } from "@/core/visuals/lib/visual-bump";

import { describeBumpUpload } from "./VisualSubmeshMaterial.utils";

interface IVisualSubmeshMaterialProps extends BaseComponentProps {
  /** Material resolved for the submesh's texture, or null when it declares no texture. */
  material: Nullable<XrayMaterialDescriptor>;
  /** Upload status of the bump pair, absent when the material has none. */
  status?: Nullable<IVisualBumpStatus>;
}

/**
 * Material rows of a submesh: the bump declaration and its two inputs, the detail texture, the shading and the upload.
 */
export function VisualSubmeshMaterial({
  "data-testid": dataTestId,
  id,
  className,
  material,
  status = null,
}: IVisualSubmeshMaterialProps): ReactElement | null {
  if (!material) {
    return null;
  }

  const outcome: IMaterialStateDescriptor = describeBumpOutcome(material.outcome);
  const declaration: Nullable<string> = describeBumpDeclaration(material.declaration, material.descriptor);
  const shading: Nullable<string> = describeBumpShading(material);
  const upload: Nullable<string> = describeBumpUpload(status);

  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <EditorPanelProperty
        label={"Bump"}
        value={<Chip size={"small"} color={outcome.color} variant={"outlined"} label={outcome.label} />}
      />

      {declaration ? <EditorPanelProperty label={"Declared by"} value={declaration} /> : null}

      {material.bump ? (
        <>
          <EditorPanelProperty label={"Bump map"} value={describeBumpInput(material.bump.bump)} />
          <EditorPanelProperty label={"Bump#"} value={describeBumpInput(material.bump.companion)} />
          <EditorPanelProperty label={"Height"} value={describeVirtualHeight(material.bump.virtualHeight)} />
        </>
      ) : null}

      {material.detail ? <EditorPanelProperty label={"Detail"} value={describeDetail(material.detail)} /> : null}

      {shading ? <EditorPanelProperty label={"Shading"} value={shading} /> : null}

      {upload ? <EditorPanelProperty label={"Bump upload"} value={upload} /> : null}
    </div>
  );
}
