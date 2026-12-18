import { CompareIcon } from "@xrf/ui/icons/compare";
import { EditNoteIcon } from "@xrf/ui/icons/edit-note";
import { GradientIcon } from "@xrf/ui/icons/gradient";
import { InfoIcon } from "@xrf/ui/icons/info";
import { LayersIcon } from "@xrf/ui/icons/layers";
import { TuneIcon } from "@xrf/ui/icons/tune";

import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { TextureChannelsPanel } from "@/core/textures/components/panels/TextureChannelsPanel";
import { TextureFilesPanel } from "@/core/textures/components/panels/TextureFilesPanel";
import { TextureMaterialPanel } from "@/core/textures/components/panels/TextureMaterialPanel";
import { TextureBumpPanel } from "@/tools/textures-editor/components/panels/TextureBumpPanel";
import { TextureDescriptorPanel } from "@/tools/textures-editor/components/panels/TextureDescriptorPanel";
import { TextureFormatsPanel } from "@/tools/textures-editor/components/panels/TextureFormatsPanel";
import { ETexturePanelId } from "@/tools/textures-editor/lib/panels/texture-panel-id";

/**
 * The panels the workbench offers, all of them about the one texture that is open.
 *
 * @returns The panels to register.
 */
export const TEXTURES_EDITOR_PANELS: Array<IShellPanel> = [
  {
    icon: <EditNoteIcon />,
    id: ETexturePanelId.DESCRIPTOR,
    isOpenByDefault: true,
    label: "Descriptor",
    render: () => <TextureDescriptorPanel />,
  },
  {
    icon: <CompareIcon />,
    id: ETexturePanelId.FORMATS,
    isOpenByDefault: false,
    label: "Formats",
    render: () => <TextureFormatsPanel />,
  },
  {
    icon: <GradientIcon />,
    id: ETexturePanelId.BUMP,
    isOpenByDefault: false,
    label: "Bump",
    render: () => <TextureBumpPanel />,
  },
  {
    icon: <InfoIcon />,
    id: ETexturePanelId.MATERIAL,
    isOpenByDefault: false,
    label: "Material",
    render: () => <TextureMaterialPanel />,
  },
  {
    icon: <LayersIcon />,
    id: ETexturePanelId.FILES,
    isOpenByDefault: false,
    label: "Files",
    render: () => <TextureFilesPanel />,
  },
  {
    icon: <TuneIcon />,
    id: ETexturePanelId.CHANNELS,
    isOpenByDefault: false,
    label: "Channels",
    render: () => <TextureChannelsPanel />,
  },
];
