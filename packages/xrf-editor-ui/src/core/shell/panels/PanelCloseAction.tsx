import { CommandBus } from "@wirestate/core";
import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { CloseIcon } from "@xrf/ui/icons/close";
import { ReactElement, useCallback, useEffect, useRef, useState } from "react";

import { IPanelSideCommand, PANEL_CLOSE_COMMAND } from "@/core/shell/panels/panel-messages";
import { TShellPanelSide } from "@/core/shell/panels/shell-panel";

/**
 * Button that closes the docked panel it is drawn in.
 *
 * It reads its side from the slot around it, and draws nothing outside one.
 */
export function PanelCloseAction(): ReactElement {
  const commandBus: CommandBus = useInjection(CommandBus);
  const ref = useRef<Nullable<HTMLSpanElement>>(null);

  const [side, setSide] = useState<Nullable<TShellPanelSide>>(null);

  const onClose = useCallback(() => {
    if (side) {
      commandBus.execute<void, IPanelSideCommand>(PANEL_CLOSE_COMMAND, { side }, { optional: true });
    }
  }, [commandBus, side]);

  useEffect(() => {
    const hosted: Nullable<string> = ref.current?.closest("[data-panel-side]")?.getAttribute("data-panel-side") ?? null;

    setSide(hosted as Nullable<TShellPanelSide>);
  }, []);

  return (
    <span ref={ref} className={"inline-flex"}>
      {side === null ? null : (
        <EditorIconAction
          data-testid={"panel-close"}
          label={"Close panel"}
          description={"Close this panel"}
          icon={<CloseIcon />}
          onClick={onClose}
        />
      )}
    </span>
  );
}
