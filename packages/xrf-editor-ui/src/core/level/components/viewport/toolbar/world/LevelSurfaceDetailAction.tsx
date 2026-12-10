import { useInjection } from "@wirestate/react";
import { ERenderTerrainTiling } from "@xrf/ipc/types/xrf-renderer-contract";
import { Optional } from "@xrf/types";
import { EditorPopoverGroup, EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { TextureIcon } from "@xrf/ui/icons/texture";
import { ReactElement } from "react";

import { useLevelFeatureOverride } from "@/core/level/components/viewport/toolbar/use-level-feature-override";
import {
  LEVEL_SETTINGS_RESET_LABEL,
  useLevelFeatureReset,
} from "@/core/level/components/viewport/toolbar/use-level-feature-reset";
import { useLevelRenderFeatures } from "@/core/level/components/viewport/toolbar/use-level-render-features";
import { LevelParallaxSettings } from "@/core/level/components/viewport/toolbar/world/LevelParallaxSettings";
import { LevelTerrainSettings } from "@/core/level/components/viewport/toolbar/world/LevelTerrainSettings";
import { toLevelModeFeature } from "@/core/level/lib/features/level-feature-options";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { LevelViewService } from "@/core/level/services/level-view";
import { isRenderParallaxDrawn } from "@/core/render/lib/features/world/render-parallax-choices";
import { explainRenderTerrainTiling } from "@/core/render/lib/features/world/render-terrain-choices";
import {
  TRenderParallaxSettings,
  TRenderTerrainSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * The surfaces' detail: their normal maps, their parallax, and the terrain's details hex-tiled or repeated, each with
 * its settings.
 * The shadings, the wireframe and the wall marks have no settings to tune, so they are chosen elsewhere.
 */
export function LevelSurfaceDetailAction({
  "data-testid": dataTestId = "level-surface-detail-action",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const { settings, features } = useLevelRenderFeatures();
  const { set: setTerrain } = useLevelFeatureOverride("terrain");

  const onParallaxReset: Optional<() => void> = useLevelFeatureReset("parallax");
  const onTerrainReset: Optional<() => void> = useLevelFeatureReset("terrain");

  const options: ILevelViewOptions = viewService.options;
  const parallax: TRenderParallaxSettings = toLevelModeFeature("parallax", settings, features);
  const isParallaxAvailable: boolean = isRenderParallaxDrawn(parallax);
  const isParallaxed: boolean = options.isParallaxed && isParallaxAvailable;
  const terrain: TRenderTerrainSettings = toLevelModeFeature("terrain", settings, features);
  const isTerrainHexTiled: boolean = terrain.tiling === ERenderTerrainTiling.HEX_TILING;

  return (
    <EditorPopoverGroup
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Surface detail"}
      description={[
        options.isNormalMapped ? "Normal maps" : "Flat",
        isParallaxed || !isParallaxAvailable ? null : "without parallax",
        isTerrainHexTiled ? "hex tiling" : null,
      ]
        .filter((it): it is string => it !== null)
        .join(", ")}
      icon={<TextureIcon />}
      isActive={options.isNormalMapped || isParallaxed || isTerrainHexTiled}
    >
      <EditorPopoverGroupSection
        label={"Normal maps"}
        description={"Shades each surface with its textures' normal maps."}
        isOn={options.isNormalMapped}
        onToggle={() => viewService.toggleOption("isNormalMapped")}
      />

      <EditorPopoverGroupSection
        label={"Parallax"}
        description={
          isParallaxAvailable
            ? "Displaces each surface by its textures' height."
            : "The settings draw neither the steep nor the parallax occlusion."
        }
        isOn={isParallaxed}
        isDisabled={!isParallaxAvailable}
        resetLabel={LEVEL_SETTINGS_RESET_LABEL}
        onToggle={() => viewService.toggleOption("isParallaxed")}
        onReset={onParallaxReset}
      >
        <LevelParallaxSettings />
      </EditorPopoverGroupSection>

      <EditorPopoverGroupSection
        data-testid={"level-terrain-tiling"}
        label={"Hex tiling"}
        description={explainRenderTerrainTiling(ERenderTerrainTiling.HEX_TILING)}
        isOn={isTerrainHexTiled}
        resetLabel={LEVEL_SETTINGS_RESET_LABEL}
        onToggle={() =>
          setTerrain({ tiling: isTerrainHexTiled ? ERenderTerrainTiling.ENGINE : ERenderTerrainTiling.HEX_TILING })
        }
        onReset={onTerrainReset}
      >
        <LevelTerrainSettings />
      </EditorPopoverGroupSection>
    </EditorPopoverGroup>
  );
}
