import { Nullable } from "@xrf/types";
import { EditorToolbarLocation, EditorToolbarSeparator, IEditorLocation } from "@xrf/ui/editor/toolbar";
import { EditorViewToggle } from "@xrf/ui/editor/view-toggle";
import { GrainIcon } from "@xrf/ui/icons/grain";
import { LightbulbIcon } from "@xrf/ui/icons/lightbulb";
import { ViewInArIcon } from "@xrf/ui/icons/view-in-ar";
import { ReactElement, useCallback } from "react";

import { RenderLightingAction } from "@/core/render/components/lighting/RenderLightingAction";
import { IRenderLighting } from "@/core/render/lib/lighting/render-lighting";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { DEFAULT_TEXTURE_LIGHTING } from "@/core/textures/lib/texture-lighting";
import { ETexturePreviewMode, ITexturePreviewOptions } from "@/core/textures/lib/texture-preview";

import { TextureBodyOptions } from "./TextureBodyOptions";
import { describeUnavailableBump, SURFACE_ONLY } from "./TextureWorkspaceToolbar.utils";

interface ITextureWorkspaceToolbarProps {
  /** Location of the session, as the last breadcrumb segment. */
  location: Nullable<IEditorLocation>;
  options: ITexturePreviewOptions;
  /** Light of the lit body, which a drag over it also changes. */
  lighting: IRenderLighting;
  /** Whether the open texture declares a bump pair, without which bump shading is disabled. */
  hasBump: boolean;
  onChangeOptions: (options: ITexturePreviewOptions) => void;
  onChangeLighting: (lighting: IRenderLighting) => void;
  /** Leaves the session. */
  onBack: () => void;
}

/**
 * Toolbar of a texture tool, controlling how the preview shows the texture.
 */
export function TextureWorkspaceToolbar({
  location,
  options,
  lighting,
  hasBump,
  onChangeOptions,
  onChangeLighting,
  onBack,
}: ITextureWorkspaceToolbarProps): ReactElement {
  const isSurface: boolean = options.mode === ETexturePreviewMode.SURFACE;

  const onToggleMode = useCallback(() => {
    onChangeOptions({
      ...options,
      mode: isSurface ? ETexturePreviewMode.IMAGE : ETexturePreviewMode.SURFACE,
    });
  }, [isSurface, options, onChangeOptions]);

  return (
    <EditorToolbar
      subtitle={location ? <EditorToolbarLocation location={location} /> : undefined}
      onBack={onBack}
      actions={
        <>
          <EditorViewToggle label={"Lit surface"} icon={<ViewInArIcon />} isOn={isSurface} onToggle={onToggleMode} />

          <EditorToolbarSeparator />

          <EditorViewToggle
            label={"Light"}
            icon={<LightbulbIcon />}
            isOn={options.isLit}
            isDisabled={!isSurface}
            unavailableTitle={SURFACE_ONLY}
            onToggle={() => onChangeOptions({ ...options, isLit: !options.isLit })}
          />

          <EditorViewToggle
            label={"Bump"}
            icon={<GrainIcon />}
            isOn={options.isNormalMapped && options.isLit}
            isDisabled={!isSurface || !hasBump || !options.isLit}
            unavailableTitle={describeUnavailableBump(isSurface, hasBump, options.isLit)}
            onToggle={() => onChangeOptions({ ...options, isNormalMapped: !options.isNormalMapped })}
          />

          <TextureBodyOptions options={options} onChangeOptions={onChangeOptions} />

          <RenderLightingAction
            lighting={lighting}
            fallback={DEFAULT_TEXTURE_LIGHTING}
            isDisabled={!isSurface}
            unavailableDescription={SURFACE_ONLY}
            onChange={onChangeLighting}
          />
        </>
      }
    />
  );
}
