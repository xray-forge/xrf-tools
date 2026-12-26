import { EditorNavList, IEditorNavListItem } from "@xrf/ui/editor/nav-list";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IArchiveConfigEditor } from "@/core/archive/services/archive-config-editor.service";
import { EditorPanelHeader } from "@/core/shell/chrome/EditorPanelHeader";

/**
 * Section of an archive configuration, as the navigation lists it.
 */
export interface IArchiveConfigSection<TSection extends string> {
  id: TSection;
  label: string;
  description: string;
  icon: ReactElement;
}

/**
 * Label of the sections panel and of its heading.
 */
export const ARCHIVE_CONFIG_SECTIONS_LABEL: string = "Configuration";

interface IArchiveConfigSectionsMenuProps<TSection extends string> extends BaseComponentProps {
  editor: IArchiveConfigEditor<TSection>;
  /** Sections, in the order they are edited. */
  sections: ReadonlyArray<IArchiveConfigSection<TSection>>;
}

/**
 * Navigation between the sections of an archive configuration, shown as the tool's left panel.
 */
export function ArchiveConfigSectionsMenu<TSection extends string>({
  "data-testid": dataTestId = "archive-config-sections-menu",
  id,
  className,
  editor,
  sections,
}: IArchiveConfigSectionsMenuProps<TSection>): ReactElement {
  const items: Array<IEditorNavListItem> = sections.map((section: IArchiveConfigSection<TSection>) => ({
    label: section.label,
    description: section.description,
    icon: section.icon,
    isSelected: editor.section === section.id,
    onClick: () => editor.openSection(section.id),
  }));

  return (
    <EditorNavList
      data-testid={dataTestId}
      id={id}
      className={className}
      header={<EditorPanelHeader title={ARCHIVE_CONFIG_SECTIONS_LABEL} />}
      sections={items}
    />
  );
}
