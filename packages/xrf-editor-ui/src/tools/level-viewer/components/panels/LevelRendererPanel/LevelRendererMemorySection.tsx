import { formatBytes, formatCount, formatPercent } from "@xrf/format";
import { RenderMemoryReport, RenderMemorySection } from "@xrf/ipc/types/xrf-renderer-contract";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

/**
 * Formats a section's bytes, its share of the total and its resource count.
 *
 * @param section - Memory section of the GPU allocator.
 * @param allocated - Total allocated bytes, or null when not reported, which leaves the share out.
 * @returns The formatted line.
 */
function formatSection(section: RenderMemorySection, allocated: number | null): string {
  const share: string = allocated ? ` · ${formatPercent(section.bytes / allocated, 1)}` : "";

  return `${formatBytes(section.bytes)}${share} · ${formatCount(section.count)}`;
}

interface ILevelRendererMemorySectionProps extends BaseComponentProps {
  /** GPU memory held by the renderer. */
  memory: RenderMemoryReport;
}

/**
 * Allocated GPU memory by the renderer's resource names, or a note when the backend reports none.
 *
 * Sections come largest first, with the smallest summed into one.
 */
export function LevelRendererMemorySection({
  "data-testid": dataTestId = "level-renderer-memory-section",
  id,
  className,
  memory,
}: ILevelRendererMemorySectionProps): ReactElement {
  const sections: ReadonlyArray<RenderMemorySection> = memory.sections ?? [];

  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"GPU memory"}>
      {sections.length === 0 ? (
        <EditorPanelProperty label={"Sections"} value={"Not reported"} />
      ) : (
        sections.map((section: RenderMemorySection) => (
          <EditorPanelProperty
            key={section.name}
            label={section.name}
            value={formatSection(section, memory.allocated)}
          />
        ))
      )}
    </EditorPanelSection>
  );
}
