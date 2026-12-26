import { useInjection } from "@wirestate/react";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { List } from "@xrf/ui/list";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback, useMemo, useState } from "react";

import { EditorSearchHeader } from "@/core/shell/chrome/EditorSearchHeader";
import { isSameCell } from "@/core/sprite-equipment/lib";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";

import { IEquipmentSpriteRow, toEquipmentSpriteRows } from "./equipment-sprite-rows";
import { EquipmentSpriteRow } from "./EquipmentSpriteRow";

/**
 * Panel that lists every section on the sheet and selects one on click.
 */
export function EquipmentSpritesPanel({
  "data-testid": dataTestId = "equipment-sprites-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);
  const documentService: EquipmentDocumentService = useInjection(EquipmentDocumentService);

  const [query, setQuery] = useState<string>("");

  const { selectedCell, selectedSprite } = gridService;
  const rows: Array<IEquipmentSpriteRow> = useMemo(
    () => toEquipmentSpriteRows(gridService.layout, query),
    [gridService.layout, query]
  );

  const onClear = useCallback(() => setQuery(""), []);

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex h-full min-h-0 flex-col", className)}>
      <EditorSearchHeader
        title={"Sprites"}
        count={rows.length}
        query={query}
        placeholder={"Filter by section or config"}
        ariaLabel={"Filter sprites"}
        onClear={onClear}
        onQueryChange={setQuery}
      />

      <List dense={true} className={"min-h-0 grow overflow-auto py-0"}>
        {rows.map((row: IEquipmentSpriteRow) => (
          <EquipmentSpriteRow
            key={row.sprite.section}
            sprite={row.sprite}
            isSelected={
              selectedSprite ? selectedSprite.section === row.sprite.section : isSameCell(selectedCell, row.cell)
            }
            isUnsaved={documentService.renders.isEdited(row.sprite.section)}
            onReveal={() => gridService.revealSprite(row.sprite)}
          />
        ))}
      </List>

      {rows.length ? null : (
        <EditorPanelEmpty
          label={gridService.layout ? "No item on the sheet matches that." : "No sheet open. Its items list here."}
        />
      )}
    </div>
  );
}
