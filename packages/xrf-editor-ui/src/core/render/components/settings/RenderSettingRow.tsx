import { BaseComponentProps } from "@xrf/ui/element-types";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { SliderFormRow } from "@xrf/ui/form/slider-row";
import { ReactElement, useCallback } from "react";

import {
  describeRenderSetting,
  describeRenderSettingChoice,
  ERenderSettingControl,
  isRenderSettingInert,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

export interface IRenderSettingRowProps<G, K extends keyof G> extends BaseComponentProps {
  /** Control declarations of the group's settings. */
  settings: TRenderSettings<G>;
  /** Setting the row edits. */
  name: K;
  /** Group values as the settings resolve them. */
  group: G;
  /** Every feature as the settings resolve them, which a setting's rule may read. */
  features: IRenderFeatureSettings;
  /** Whether the row is disabled for a reason outside the features, besides its own rule. */
  isDisabled?: boolean;
  /** Options offered instead of the declared ones, such as a set narrowed outside dev mode. */
  options?: ReadonlyArray<IChoiceFormRowOption<string>>;
  /** Sets part of the group and keeps the rest. */
  onSet: (part: Partial<G>) => void;
}

/**
 * Settings row of one setting, with its description under the label.
 *
 * A `CUSTOM` setting renders nothing.
 */
export function RenderSettingRow<G, K extends keyof G>({
  "data-testid": dataTestId = "render-setting-row",
  id,
  className,
  settings,
  name,
  group,
  features,
  isDisabled = false,
  options,
  onSet,
}: IRenderSettingRowProps<G, K>): ReactElement {
  const setting = settings[name];
  const value: G[K] = group[name];
  const description: string | undefined = describeRenderSetting(setting, group, features);
  const isOff: boolean = isDisabled || isRenderSettingInert(setting, group, features);
  const onChange = useCallback((next: G[K]): void => onSet({ [name]: next } as unknown as Partial<G>), [name, onSet]);

  switch (setting.control) {
    case ERenderSettingControl.CHECKBOX:
      return (
        <CheckboxFormRow
          data-testid={dataTestId}
          id={id}
          className={className}
          label={setting.label}
          description={description}
          isChecked={value as boolean}
          isDisabled={isOff}
          onChange={(isChecked: boolean) => onChange(isChecked as G[K])}
        />
      );

    case ERenderSettingControl.CHOICE:
      return (
        <ChoiceFormRow
          data-testid={dataTestId}
          id={id}
          className={className}
          label={setting.label}
          description={describeRenderSettingChoice(setting, value as string, group, features)}
          options={options ?? setting.options}
          value={value as string}
          isDisabled={isOff}
          onChange={(chosen: string) => onChange(chosen as G[K])}
        />
      );

    case ERenderSettingControl.SLIDER:
      return (
        <SliderFormRow
          data-testid={dataTestId}
          id={id}
          className={className}
          label={setting.label}
          description={description}
          value={value as number}
          {...setting.limits}
          isDisabled={isOff}
          format={setting.format}
          onChange={(moved: number) => onChange(moved as G[K])}
        />
      );

    case ERenderSettingControl.CUSTOM:
      return <></>;
  }
}
