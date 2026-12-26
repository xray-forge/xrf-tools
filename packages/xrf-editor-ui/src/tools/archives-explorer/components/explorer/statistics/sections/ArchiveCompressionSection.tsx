import { formatBytes, formatCount } from "@xrf/format";
import { ArchiveCompression, ArchiveExtensionUsage } from "@xrf/ipc/types/xrf-archive-stats";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { StatFigure } from "@xrf/ui/stats";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useMemo } from "react";

/**
 * Formats a compression ratio as stored bytes over unpacked bytes, or a dash without unpacked bytes.
 */
function formatRatio(sizeCompressed: number, sizeReal: number): string {
  return sizeReal > 0 ? (sizeCompressed / sizeReal).toFixed(3) : "-";
}

/**
 * Compression ratio of one file extension.
 */
interface IExtensionRatio {
  extension: string;
  ratio: number;
  sizeReal: number;
}

export interface IArchiveCompressionSectionProps extends BaseComponentProps {
  compression: ArchiveCompression;
  /** Usage of each extension; one without a stored size gets no ratio. */
  extensions: Array<ArchiveExtensionUsage>;
}

/**
 * Section with the compression ratio of a volume set, in total and by extension.
 */
export function ArchiveCompressionSection({
  "data-testid": dataTestId = "archive-compression-section",
  id,
  className,
  compression,
  extensions,
}: IArchiveCompressionSectionProps): ReactElement {
  const ratios: Array<IExtensionRatio> = useMemo(() => {
    return extensions
      .reduce((ratios: Array<IExtensionRatio>, usage: ArchiveExtensionUsage) => {
        const stored: Nullable<number> = usage.sizeCompressed;

        // A group that mixes sources has no stored size, and an empty group has no ratio.
        if (stored !== null && usage.measure.sizeReal > 0) {
          ratios.push({
            extension: usage.extension ?? "(no extension)",
            ratio: stored / usage.measure.sizeReal,
            sizeReal: usage.measure.sizeReal,
          });
        }

        return ratios;
      }, [])
      .sort((first: IExtensionRatio, second: IExtensionRatio) => first.ratio - second.ratio);
  }, [extensions]);

  return (
    <DetailSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Compression"}
      description={
        "What the packer achieved, as the format recorded it. An entry stored at its own size was not compressed at all."
      }
      fact={`ratio ${formatRatio(compression.sizeCompressed, compression.sizeReal)}`}
    >
      <div className={"mb-4 flex flex-wrap gap-4"}>
        <StatFigure label={"Stored"} value={formatBytes(compression.sizeCompressed)} />
        <StatFigure label={"Unpacked"} value={formatBytes(compression.sizeReal)} />
        <StatFigure
          label={"Stored uncompressed"}
          value={formatCount(compression.storedUncompressed)}
          hint={"entries"}
        />
      </div>

      <Typography className={"mb-2 block text-text-secondary"} variant={"caption"}>
        By extension, lowest ratio first - what actually compresses.
      </Typography>

      <div className={"grid gap-y-1"}>
        {ratios.map((row: IExtensionRatio) => (
          <div key={row.extension} className={"flex justify-between gap-4 py-0.5"}>
            <Typography variant={"caption"}>{row.extension}</Typography>

            <Typography className={"text-text-secondary"} variant={"caption"}>
              {`${row.ratio.toFixed(3)} · ${formatBytes(row.sizeReal)}`}
            </Typography>
          </div>
        ))}
      </div>
    </DetailSection>
  );
}
