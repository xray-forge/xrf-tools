import { DetailSection } from "@xrf/ui/layout/detail-section";
import { ReactElement } from "react";

/**
 * Where the third-party licence notices ship: the release archive carries them as files beside the executable rather
 * than inside it.
 */
export function SettingsLicensesSection(): ReactElement {
  return (
    <DetailSection
      data-testid={"settings-licenses-section"}
      title={"Licences"}
      description={
        "xrf-editor is MIT licensed. Its licence, the notices of the third-party code compiled into it and each " +
        "bundled library's own licence are in the licenses folder beside xrf-editor.exe."
      }
    />
  );
}
