import {
  EditorPopoverCheckboxRow,
  EditorPopoverChoiceRow,
  EditorPopoverNote,
  EditorPopoverSliderRow,
} from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { ReactElement, useCallback } from "react";

import {
  describeRenderSetting,
  describeRenderSettingChoice,
  ERenderSettingControl,
  isRenderSettingInert,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

export interface IRenderSettingEntryProps<G, K extends keyof G> extends BaseComponentProps {
  /** Control declarations of the group's settings. */
  settings: TRenderSettings<G>;
  /** Setting the entry edits. */
  name: K;
  /** Group values the view draws with. */
  group: G;
  /** Every feature the view draws with, which a setting's rule may read. */
  features: IRenderFeatureSettings;
  /** Whether the entry is disabled for a reason outside the features, besides its own rule. */
  isDisabled?: boolean;
  /** Options offered instead of the declared ones, such as a set narrowed outside dev mode. */
  options?: ReadonlyArray<IChoiceFormRowOption<string>>;
  /** Sets part of the group and keeps the rest. */
  onSet: (part: Partial<G>) => void;
}

/**
 * Popover entry of one setting.
 *
 * The description shows on hovering the label, and also under the row with `isEntryDescribed`. A `CUSTOM` setting
 * renders nothing.
 */
export function RenderSettingEntry<G, K extends keyof G>({
  "data-testid": dataTestId = "render-setting-entry",
  id,
  className,
  settings,
  name,
  group,
  features,
  isDisabled = false,
  options,
  onSet,
}: IRenderSettingEntryProps<G, K>): ReactElement {
  const setting = settings[name];
  const value: G[K] = group[name];
  const label: string = setting.entryLabel ?? setting.label;
  const description: string | undefined = describeRenderSetting(setting, group, features);
  const note: string | undefined = setting.isEntryDescribed ? description : undefined;
  const isOff: boolean = isDisabled || isRenderSettingInert(setting, group, features);
  const onChange = useCallback((next: G[K]): void => onSet({ [name]: next } as unknown as Partial<G>), [name, onSet]);

  switch (setting.control) {
    case ERenderSettingControl.CHECKBOX:
      return (
        <>
          <EditorPopoverCheckboxRow
            data-testid={dataTestId}
            id={id}
            className={className}
            label={label}
            description={description}
            isChecked={value as boolean}
            isDisabled={isOff}
            onChange={(isChecked: boolean) => onChange(isChecked as G[K])}
          />

          {note ? <EditorPopoverNote>{note}</EditorPopoverNote> : null}
        </>
      );

    case ERenderSettingControl.CHOICE:
      return (
        <>
          <EditorPopoverChoiceRow
            data-testid={dataTestId}
            id={id}
            className={className}
            label={label}
            description={description}
            options={options ?? setting.options}
            value={value as string}
            isStacked={setting.isStacked}
            isDisabled={isOff}
            onChange={(chosen: string) => onChange(chosen as G[K])}
          />

          {setting.isEntryDescribed ? (
            <EditorPopoverNote>
              {describeRenderSettingChoice(setting, value as string, group, features)}
            </EditorPopoverNote>
          ) : null}
        </>
      );

    case ERenderSettingControl.SLIDER:
      return (
        <>
          <EditorPopoverSliderRow
            data-testid={dataTestId}
            id={id}
            className={className}
            label={label}
            description={description}
            value={value as number}
            {...setting.limits}
            isDisabled={isOff}
            format={setting.format}
            onChange={(moved: number) => onChange(moved as G[K])}
          />

          {note ? <EditorPopoverNote>{note}</EditorPopoverNote> : null}
        </>
      );

    case ERenderSettingControl.CUSTOM:
      return <></>;
  }
}
