import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { Tab, Tabs } from "@xrf/ui/tabs";
import { ComponentType, ReactElement, RefObject, useRef, useState } from "react";

import { RenderSliderReference } from "@/core/render/components/controls/RenderSliderReference";
import { ERenderSliderReferenceSource } from "@/core/render/lib/settings/choice/render-slider-reference-source";
import { RenderSettingsService } from "@/core/render/services/render-settings";

import {
  ERenderSettingsTab,
  IRenderSettingsTab,
  isCustomRenderSettingsTab,
  isPresetRenderSettingsTab,
  RENDER_SETTINGS_TABS,
} from "./render-settings-tabs";
import { SettingsRendererPreset } from "./SettingsRendererPreset";

/**
 * Render settings of every viewport, in tabs.
 *
 * The preset is shown above every tab it affects, and a tab is marked when it differs from the preset. Sliders show the
 * preset's value and reset to it.
 */
export function SettingsRenderSection(): ReactElement {
  const renderSettingsService: RenderSettingsService = useInjection(RenderSettingsService);

  const rootRef: RefObject<Nullable<HTMLDivElement>> = useRef<Nullable<HTMLDivElement>>(null);
  const [tabId, setTabId] = useState<ERenderSettingsTab>(ERenderSettingsTab.DISPLAY);
  const tab: IRenderSettingsTab =
    RENDER_SETTINGS_TABS.find((it: IRenderSettingsTab) => it.id === tabId) ?? RENDER_SETTINGS_TABS[0];

  return (
    <div ref={rootRef} className={"flex scroll-mt-6 flex-col gap-6"}>
      <Tabs
        className={"sticky -top-6 z-1 border-b border-divider surface-content"}
        value={tab.id}
        variant={"scrollable"}
        onChange={(_: unknown, id: ERenderSettingsTab) => {
          setTabId(id);
          // A tab opens at its top rather than at the previous tab's scroll position.
          rootRef.current?.scrollIntoView({ block: "start" });
        }}
      >
        {RENDER_SETTINGS_TABS.map((it: IRenderSettingsTab) => (
          <Tab
            key={it.id}
            value={it.id}
            label={
              <span className={"flex items-center gap-1.5"}>
                {it.label}
                {isCustomRenderSettingsTab(
                  it,
                  renderSettingsService.rendererFeatures,
                  renderSettingsService.rendererChoice.preset
                ) ? (
                  <span
                    aria-label={"changed from the preset"}
                    className={"size-1.5 rounded-full bg-primary"}
                    role={"img"}
                  />
                ) : null}
              </span>
            }
          />
        ))}
      </Tabs>

      {isPresetRenderSettingsTab(tab) ? <SettingsRendererPreset /> : null}

      <RenderSliderReference source={ERenderSliderReferenceSource.PRESET}>
        {tab.sections.map((Section: ComponentType, index: number) => (
          <Section key={index} />
        ))}
      </RenderSliderReference>
    </div>
  );
}
