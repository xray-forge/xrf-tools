import { ReactElement } from "react";

import { IRenderSettingRowProps, RenderSettingRow } from "@/core/render/components/settings/RenderSettingRow";

export interface IRenderSettingRowsProps<G> extends Omit<IRenderSettingRowProps<G, keyof G>, "name"> {
  /** Settings to show, top to bottom. */
  names: ReadonlyArray<keyof G>;
}

/**
 * Settings rows of several settings of one group, in the given order.
 */
export function RenderSettingRows<G>({ names, ...props }: IRenderSettingRowsProps<G>): ReactElement {
  return (
    <>
      {names.map((name: keyof G) => (
        <RenderSettingRow
          key={String(name)}
          data-testid={`render-setting-row-${String(name)}`}
          name={name}
          {...props}
        />
      ))}
    </>
  );
}
