import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { EditorToolbarSeparator } from "@xrf/ui/editor/toolbar";
import { EditorViewToggle } from "@xrf/ui/editor/view-toggle";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { GrainIcon } from "@xrf/ui/icons/grain";
import { GridOnIcon } from "@xrf/ui/icons/grid-on";
import { HexagonIcon } from "@xrf/ui/icons/hexagon";
import { OpacityIcon } from "@xrf/ui/icons/opacity";
import { PolylineIcon } from "@xrf/ui/icons/polyline";
import { TextureIcon } from "@xrf/ui/icons/texture";
import { ThreeDRotationIcon } from "@xrf/ui/icons/three-d-rotation";
import { ReactElement, ReactNode, useCallback } from "react";

import { RenderLightingAction } from "@/core/render/components/lighting/RenderLightingAction";
import { IRenderLighting } from "@/core/render/lib/lighting/render-lighting";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { DEFAULT_VISUAL_LIGHTING, IVisualPreviewViewOptions } from "@/core/visuals/lib/scene";

import { VisualMeshDetail } from "./VisualMeshDetail";

interface IVisualPreviewToolbarProps extends BaseComponentProps {
  subtitle?: ReactNode;
  options: IVisualPreviewViewOptions;
  /** Preview lighting, which the file does not define. */
  lighting: IRenderLighting;
  /** Position in each submesh's collapse chain, from 0 for full detail to 1 for the coarsest. */
  detail: number;
  /** Whether the model has a bind pose to draw. */
  hasSkeleton: boolean;
  /** Whether any material of the model has a bump pair. */
  hasBump: boolean;
  /** Whether any surface of the model reads its texture's alpha channel. */
  hasAlpha: boolean;
  /** Whether any submesh has more than one detail level. */
  hasDetailLevels: boolean;
  /** Reason the view options are disabled, while the viewport shows the model in another form. */
  unavailableReason?: string;
  onChangeOptions: (options: IVisualPreviewViewOptions) => void;
  onChangeLighting: (lighting: IRenderLighting) => void;
  onChangeDetail: (detail: number) => void;
  onBack?: () => void;
  onBrowse?: () => void;
}

/**
 * Toolbar of a visual preview: session actions, view toggles, mesh detail and lighting.
 */
export function VisualPreviewToolbar({
  "data-testid": dataTestId,
  id,
  className,
  subtitle,
  options,
  lighting,
  detail,
  hasDetailLevels,
  hasSkeleton,
  hasBump,
  hasAlpha,
  unavailableReason,
  onChangeOptions,
  onChangeLighting,
  onChangeDetail,
  onBack,
  onBrowse,
}: IVisualPreviewToolbarProps): ReactElement {
  const isUnavailable: boolean = unavailableReason !== undefined;

  /**
   * Flips one view option.
   */
  const onToggle = useCallback(
    (option: keyof IVisualPreviewViewOptions) => {
      onChangeOptions({ ...options, [option]: !options[option] });
    },
    [options, onChangeOptions]
  );

  return (
    <EditorToolbar
      data-testid={dataTestId}
      id={id}
      className={className}
      subtitle={subtitle}
      onBack={onBack}
      actions={
        <>
          {onBrowse ? (
            <>
              <EditorIconAction
                label={"Browse folder"}
                description={"Browse the folder this model sits in"}
                icon={<AccountTreeIcon />}
                onClick={onBrowse}
              />

              <EditorToolbarSeparator />
            </>
          ) : null}

          <EditorViewToggle
            label={"Wireframe"}
            icon={<HexagonIcon />}
            isOn={options.isWireframe}
            isDisabled={isUnavailable}
            unavailableTitle={unavailableReason}
            onToggle={() => onToggle("isWireframe")}
          />

          <EditorViewToggle
            label={"Uv checkerboard"}
            icon={<TextureIcon />}
            isOn={options.isCheckerVisible}
            isDisabled={isUnavailable}
            unavailableTitle={unavailableReason}
            onToggle={() => onToggle("isCheckerVisible")}
          />

          <EditorViewToggle
            label={"Alpha"}
            icon={<OpacityIcon />}
            isOn={options.isAlphaVisible}
            isDisabled={isUnavailable || !hasAlpha}
            unavailableTitle={unavailableReason ?? "No surface of this model reads alpha"}
            onToggle={() => onToggle("isAlphaVisible")}
          />

          <EditorViewToggle
            label={"Bump"}
            icon={<GrainIcon />}
            isOn={options.isNormalMapped}
            isDisabled={isUnavailable || !hasBump}
            unavailableTitle={unavailableReason ?? "No bump material in this model"}
            onToggle={() => onToggle("isNormalMapped")}
          />

          <EditorToolbarSeparator />

          <EditorViewToggle
            label={"Skeleton"}
            icon={<PolylineIcon />}
            isOn={options.isSkeletonVisible}
            isDisabled={isUnavailable || !hasSkeleton}
            unavailableTitle={unavailableReason ?? "No skeleton in this model"}
            onToggle={() => onToggle("isSkeletonVisible")}
          />

          <EditorViewToggle
            label={"Grid"}
            icon={<GridOnIcon />}
            isOn={options.isGridVisible}
            isDisabled={isUnavailable}
            unavailableTitle={unavailableReason}
            onToggle={() => onToggle("isGridVisible")}
          />

          <EditorViewToggle
            label={"Axes"}
            icon={<ThreeDRotationIcon />}
            isOn={options.isAxesVisible}
            isDisabled={isUnavailable}
            unavailableTitle={unavailableReason}
            onToggle={() => onToggle("isAxesVisible")}
          />

          <EditorToolbarSeparator />

          <VisualMeshDetail detail={detail} hasDetailLevels={hasDetailLevels} onChange={onChangeDetail} />

          <RenderLightingAction
            lighting={lighting}
            fallback={DEFAULT_VISUAL_LIGHTING}
            isDisabled={isUnavailable}
            unavailableDescription={unavailableReason}
            onChange={onChangeLighting}
          />
        </>
      }
    />
  );
}
