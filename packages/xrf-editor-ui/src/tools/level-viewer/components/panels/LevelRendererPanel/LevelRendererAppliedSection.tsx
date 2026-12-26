import { RenderAppliedReport, RenderViewOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import {
  ILevelAppliedReadout,
  ILevelAppliedSection,
  LEVEL_APPLIED_SECTIONS,
} from "@/tools/level-viewer/lib/panels/level-applied-readouts";

interface ILevelRendererAppliedSectionProps extends BaseComponentProps {
  /** Values the renderer draws with, or null before its first report. */
  applied: Nullable<RenderAppliedReport>;
  /** Values requested for the level, compared with the applied ones. */
  requested: RenderViewOptions;
}

/**
 * Read-only sections with the values the renderer applies, from `LEVEL_APPLIED_SECTIONS`.
 *
 * A value the renderer changed also shows the requested one.
 */
export function LevelRendererAppliedSection({
  "data-testid": dataTestId = "level-renderer-applied-section",
  id,
  className,
  applied,
  requested,
}: ILevelRendererAppliedSectionProps): ReactElement {
  if (!applied) {
    return (
      <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Applied"}>
        <EditorPanelProperty label={"Renderer"} value={"Not drawing yet"} />
      </EditorPanelSection>
    );
  }

  return (
    <>
      {LEVEL_APPLIED_SECTIONS.filter((section: ILevelAppliedSection) => section.isShown?.(applied) ?? true).map(
        (section: ILevelAppliedSection, index: number) => (
          <EditorPanelSection
            key={section.title}
            data-testid={index === 0 ? dataTestId : undefined}
            id={index === 0 ? id : undefined}
            className={index === 0 ? className : undefined}
            title={section.title}
          >
            {section.readouts.map((readout: ILevelAppliedReadout) => {
              const value: Nullable<string> = readout.read(applied, requested);

              return value === null ? null : (
                <EditorPanelProperty
                  key={readout.label}
                  label={readout.label}
                  value={value}
                  isMonospace={readout.isMonospace}
                />
              );
            })}
          </EditorPanelSection>
        )
      )}
    </>
  );
}
