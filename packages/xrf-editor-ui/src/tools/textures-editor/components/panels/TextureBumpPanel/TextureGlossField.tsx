import { Nullable } from "@xrf/types";
import { EditorPopoverNote, EditorPopoverSliderRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

interface ITextureGlossFieldProps extends BaseComponentProps {
  value: number;
  /** Mean gloss below which the backend reports a dark surface, or null until its vocabulary is read. */
  minimum: Nullable<number>;
  isDisabled?: boolean;
  onChange: (value: number) => void;
}

/**
 * Formats a gloss level for the slider.
 */
function formatGloss(value: number): string {
  return value.toFixed(2);
}

/**
 * Slider of the gloss level of the whole surface, for a texture without a gloss mask.
 *
 * It warns about a dark surface before the run, since a constant level is its own mean. The mean of a mask is only
 * known from the outcome.
 */
export function TextureGlossField({
  "data-testid": dataTestId = "texture-gloss-field",
  id,
  className,
  value,
  minimum,
  isDisabled = false,
  onChange,
}: ITextureGlossFieldProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <EditorPopoverSliderRow
        label={"Gloss level"}
        description={"The one level the whole surface takes, without a mask"}
        value={value}
        min={0}
        max={1}
        step={0.05}
        format={formatGloss}
        isDisabled={isDisabled}
        onChange={onChange}
      />

      {minimum !== null && value < minimum ? (
        <EditorPopoverNote tone={"warning"}>
          {`Below ${minimum}, the surface shows almost no specular response. The pair is still written.`}
        </EditorPopoverNote>
      ) : null}
    </div>
  );
}
