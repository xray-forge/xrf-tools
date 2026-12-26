import { EToolId } from "@/core/routing/tool";
import { IPathField, usePathField } from "@/core/ui/form/use-path-field";

/**
 * Field id shared by every tool that offers an additional root. Each tool remembers its own value.
 */
const FIELD_ID: string = "asset-root";

/**
 * Creates the field for an additional tree, searched after the one the tool opened. It is optional.
 *
 * @param tool - Tool the field belongs to, which scopes its value and history.
 * @param isDisabled - Whether selection is disabled, usually while the tool is busy.
 * @returns The field.
 */
export function useAssetRootField(tool: EToolId, isDisabled?: boolean): IPathField {
  return usePathField({
    tool,
    id: FIELD_ID,
    isDirectory: true,
    isDisabled,
    isRequired: false,
    title: "Select a game installation or game data directory",
  });
}
