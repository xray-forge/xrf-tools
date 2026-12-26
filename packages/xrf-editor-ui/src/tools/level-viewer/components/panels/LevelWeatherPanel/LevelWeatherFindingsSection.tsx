import { EnvironmentFinding } from "@xrf/ipc/types/xrf-environment";
import { EditorPanelSection, EditorPanelSectionEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

interface ILevelWeatherFindingsSectionProps extends BaseComponentProps {
  /** Logical path of the cycle's config. */
  file: string;
  findings: ReadonlyArray<EnvironmentFinding>;
}

/**
 * Problems in the playing cycle's config, each with its rule, section and key.
 */
export function LevelWeatherFindingsSection({
  "data-testid": dataTestId = "level-weather-findings-section",
  id,
  className,
  file,
  findings,
}: ILevelWeatherFindingsSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Findings"} caption={file}>
      {findings.length ? (
        <ul className={"flex flex-col gap-2"}>
          {findings.map((finding: EnvironmentFinding, index: number) => (
            <li key={index} className={"min-w-0"}>
              <Typography className={"block wrap-anywhere"} variant={"body2"}>
                {finding.message}
              </Typography>
              <Typography className={"block wrap-anywhere text-text-secondary"} variant={"caption"}>
                {[finding.rule, finding.section ? `[${finding.section}]` : null, finding.key]
                  .filter(Boolean)
                  .join(" · ")}
              </Typography>
            </li>
          ))}
        </ul>
      ) : (
        <EditorPanelSectionEmpty label={"Nothing wrong in its config."} />
      )}
    </EditorPanelSection>
  );
}
