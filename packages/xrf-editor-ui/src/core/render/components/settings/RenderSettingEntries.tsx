import { ReactElement } from "react";

import { IRenderSettingEntryProps, RenderSettingEntry } from "@/core/render/components/settings/RenderSettingEntry";

export interface IRenderSettingEntriesProps<G> extends Omit<IRenderSettingEntryProps<G, keyof G>, "name"> {
  /** Settings to show, top to bottom. */
  names: ReadonlyArray<keyof G>;
}

/**
 * Popover entries of several settings of one group, in the given order.
 */
export function RenderSettingEntries<G>({ names, ...props }: IRenderSettingEntriesProps<G>): ReactElement {
  return (
    <>
      {names.map((name: keyof G) => (
        <RenderSettingEntry
          key={String(name)}
          data-testid={`render-setting-entry-${String(name)}`}
          name={name}
          {...props}
        />
      ))}
    </>
  );
}
