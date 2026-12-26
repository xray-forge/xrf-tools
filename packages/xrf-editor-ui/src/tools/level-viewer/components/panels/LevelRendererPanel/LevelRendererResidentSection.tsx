import { formatBytes, formatCount } from "@xrf/format";
import { RenderLoadReport, RenderMemoryReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

/**
 * Returns whether the report holds a byte count.
 *
 * @param bytes - Byte count, which a report may leave out.
 * @returns Whether it is a finite number.
 */
function isReported(bytes: unknown): bytes is number {
  return typeof bytes === "number" && Number.isFinite(bytes);
}

/**
 * Formats the allocated GPU memory and the reserve it comes from.
 *
 * @param memory - GPU memory held by the renderer.
 * @returns The formatted sizes, or "Not reported" for a build or backend without allocator reports.
 */
function formatAllocated(memory: RenderMemoryReport): string {
  if (!isReported(memory.allocated)) {
    return "Not reported";
  }

  return isReported(memory.reserved)
    ? `${formatBytes(memory.allocated)} of ${formatBytes(memory.reserved)} reserved`
    : formatBytes(memory.allocated);
}

/**
 * Formats the peak of allocated GPU memory since the renderer started.
 *
 * @param memory - GPU memory held by the renderer.
 * @returns The formatted size, or "Not reported".
 */
function formatPeak(memory: RenderMemoryReport): string {
  return isReported(memory.peakAllocated) ? formatBytes(memory.peakAllocated) : "Not reported";
}

/**
 * Formats the video memory the process uses, DLSS and the driver included, and its current budget.
 *
 * @param memory - GPU memory held by the renderer.
 * @returns The formatted sizes, or "Not reported" when the driver gives none.
 */
function formatVideoMemory(memory: RenderMemoryReport): string {
  if (!isReported(memory.used)) {
    return "Not reported";
  }

  return isReported(memory.budget)
    ? `${formatBytes(memory.used)} used of ${formatBytes(memory.budget)} budget`
    : `${formatBytes(memory.used)} used`;
}

interface ILevelRendererResidentSectionProps extends BaseComponentProps {
  /** Load progress of the level, or null before the first report. */
  load: Nullable<RenderLoadReport>;
  /** GPU memory held by the renderer. */
  memory: RenderMemoryReport;
}

/**
 * Loaded sectors and textures, the allocated GPU memory with its peak, and the video memory.
 */
export function LevelRendererResidentSection({
  "data-testid": dataTestId = "level-renderer-resident-section",
  id,
  className,
  load,
  memory,
}: ILevelRendererResidentSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Resident"}>
      <EditorPanelProperty
        label={"Sectors"}
        value={`${formatCount(load?.sectors ?? 0)} of ${formatCount(load?.sectorsTotal ?? 0)}`}
      />
      <EditorPanelProperty
        label={"Textures"}
        value={`${formatCount(load?.textures ?? 0)} of ${formatCount(load?.texturesTotal ?? 0)}`}
      />
      <EditorPanelProperty label={"GPU memory"} value={formatAllocated(memory)} />
      <EditorPanelProperty label={"GPU memory peak"} value={formatPeak(memory)} />
      <EditorPanelProperty label={"Video memory"} value={formatVideoMemory(memory)} />
      <EditorPanelProperty
        label={"Video memory total"}
        value={isReported(memory.total) ? formatBytes(memory.total) : "Not reported"}
      />
    </EditorPanelSection>
  );
}
