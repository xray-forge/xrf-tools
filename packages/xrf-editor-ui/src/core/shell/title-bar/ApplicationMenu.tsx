import { Nullable } from "@xrf/types";
import { ButtonBase } from "@xrf/ui/button";
import { Tooltip } from "@xrf/ui/overlay";
import { IMenubarMenu, Menubar } from "@xrf/ui/shell/menubar";
import { MenuGlyph } from "@xrf/ui/shell/window-controls";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback, useState } from "react";

import { useApplicationMenus } from "@/core/shell/menu/use-application-menus";
import { useMenubarAccessKeys } from "@/core/shell/menu/use-menubar-access-keys";

/**
 * Input that showed the menubar: a click also opens File, while a key only focuses the bar.
 */
type TMenubarShownBy = "pointer" | "keyboard";

/**
 * Application menu in the caption: a button that is replaced by the menubar while in use.
 */
export function ApplicationMenu(): ReactElement {
  const menus: Array<IMenubarMenu> = useApplicationMenus();

  const [shownBy, setShownBy] = useState<Nullable<TMenubarShownBy>>(null);

  const onClick = useCallback(() => setShownBy("pointer"), []);

  const onAccessKey = useCallback(() => setShownBy("keyboard"), []);

  const onCollapse = useCallback(() => setShownBy(null), []);

  useMenubarAccessKeys(onAccessKey);

  // The button keeps its space under the open menubar, which covers the hidden breadcrumb, so nothing in the caption
  // moves. The right margin matches the mark's, so the glyph is spaced evenly between the mark and the title.
  return (
    <div className={"relative mr-2 flex shrink-0 items-center"}>
      <Tooltip describeChild title={"Menu (Alt)"}>
        <ButtonBase
          aria-expanded={shownBy !== null}
          aria-haspopup={"menu"}
          aria-label={"Menu"}
          className={cn(
            "size-7 shrink-0 rounded-control text-text-primary hover:bg-action-hover",
            "focus-visible:outline-1 focus-visible:outline-offset-1 focus-visible:outline-primary",
            shownBy ? "invisible" : null
          )}
          disableRipple={true}
          onClick={onClick}
        >
          <MenuGlyph />
        </ButtonBase>
      </Tooltip>

      {shownBy ? (
        <Menubar
          className={"absolute top-0 left-0 z-10"}
          label={"Application menu"}
          menus={menus}
          isFirstMenuOpen={shownBy === "pointer"}
          onCollapse={onCollapse}
        />
      ) : null}
    </div>
  );
}
