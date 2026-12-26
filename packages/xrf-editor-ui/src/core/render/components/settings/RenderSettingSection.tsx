import { EditorPopoverGroupSection } from "@xrf/ui/editor/popover-group";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, ReactNode } from "react";

import { RenderSettingEntries } from "@/core/render/components/settings/RenderSettingEntries";
import {
  describeRenderSetting,
  isRenderSettingInert,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Names of a group's boolean settings, any of which can head a section.
 */
export type TRenderSwitchKey<G> = { [K in keyof G]: G[K] extends boolean ? K : never }[keyof G];

export interface IRenderSettingSectionProps<G> extends BaseComponentProps {
  /** Control declarations of the group's settings. */
  settings: TRenderSettings<G>;
  /** Switch that heads the section. */
  name: TRenderSwitchKey<G>;
  /** Settings shown as entries below the switch, top to bottom. */
  names: ReadonlyArray<keyof G>;
  /** Group values the view draws with. */
  group: G;
  /** Every feature the view draws with, which a setting's rule may read. */
  features: IRenderFeatureSettings;
  /** Note under the heading, such as a description of the mode in use. */
  note?: string;
  /** Sets part of the group and keeps the rest. */
  onSet: (part: Partial<G>) => void;
  /** Extra actions at the end of the heading, such as a pick in the view. */
  actions?: ReactNode;
}

/**
 * Popover section headed by a group's switch, with other settings of the group as entries below.
 *
 * The switch and each entry are disabled by their own rules.
 */
export function RenderSettingSection<G>({
  "data-testid": dataTestId = "render-setting-section",
  id,
  className,
  settings,
  name,
  names,
  group,
  features,
  note,
  onSet,
  actions,
}: IRenderSettingSectionProps<G>): ReactElement {
  const setting = settings[name];
  const isOn: boolean = group[name] as boolean;

  return (
    <EditorPopoverGroupSection
      data-testid={dataTestId}
      id={id}
      className={className}
      label={setting.entryLabel ?? setting.label}
      description={describeRenderSetting(setting, group, features)}
      note={note}
      isOn={isOn}
      isDisabled={isRenderSettingInert(setting, group, features)}
      actions={actions}
      onToggle={() => onSet({ [name]: !isOn } as unknown as Partial<G>)}
    >
      <RenderSettingEntries settings={settings} names={names} group={group} features={features} onSet={onSet} />
    </EditorPopoverGroupSection>
  );
}
