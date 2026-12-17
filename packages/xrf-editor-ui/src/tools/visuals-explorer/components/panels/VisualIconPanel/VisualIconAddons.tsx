import { useInjection } from "@wirestate/react";
import { WeaponAddon } from "@xrf/ipc/types/xrf-weapon";
import { Nullable } from "@xrf/types";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverSwitchRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IVisualAddon } from "@/tools/visuals-explorer/lib/items/visual-addons";
import { VisualItemsService } from "@/tools/visuals-explorer/services/visual-items";

/**
 * Fits the weapon on screen with the addons its config takes, and nothing for any other item.
 */
export function VisualIconAddons({
  "data-testid": dataTestId = "visual-icon-addons",
  id,
  className,
}: BaseComponentProps): Nullable<ReactElement> {
  const itemsService: VisualItemsService = useInjection(VisualItemsService);

  const { addons } = itemsService;

  if (!addons.length) {
    return null;
  }

  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Addons"}>
      {addons.map((addon: IVisualAddon) => (
        <EditorPopoverSwitchRow
          key={addon.slot.kind}
          label={addon.label}
          description={`Fits ${addon.slot.addons.map((it: WeaponAddon) => it.section).join(", ") || "no item of the configs"}`}
          isChecked={addon.isFitted}
          onChange={(isFitted: boolean) => itemsService.setAddonFitted(addon, isFitted)}
        />
      ))}
    </EditorPanelSection>
  );
}
