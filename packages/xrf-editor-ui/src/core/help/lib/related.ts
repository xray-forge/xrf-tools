import { Nullable } from "@xrf/types";

import { EToolId, EToolStatus, IToolDescriptor } from "@/core/routing/tool";
import { TOOL_CATALOG } from "@/ToolCatalog";

/**
 * Returns the descriptors of a help entry's related tools, without those still planned.
 */
export function selectRelatedTools(relatedTools: ReadonlyArray<EToolId> = []): Array<IToolDescriptor> {
  return relatedTools
    .map((id: EToolId) => TOOL_CATALOG.findToolById(id))
    .filter(
      (tool: Nullable<IToolDescriptor>): tool is IToolDescriptor => tool !== null && tool.status === EToolStatus.READY
    );
}
