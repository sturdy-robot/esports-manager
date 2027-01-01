// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useId, useState } from "react";
import type { Part, Photo } from "../../bindings";
import { Button } from "../../components/ui/Button";
import { Dialog } from "../../components/ui/Dialog";
import { Icon } from "../../components/ui/Icon";
import { PartPicture } from "../../components/ui/PartPicture";
import { PhotoSquare } from "../../components/ui/PhotoSquare";
import { useImage } from "../../hooks/useImage";
import { firstPart } from "../../lib/part";
import type { Draft } from "./choices";
import { PartControls } from "./PartControls";
import { PhotoFileButton } from "./PhotoFileButton";

interface CutDialogProps {
  readonly photo: Photo;
  /** Who the picture is of. */
  readonly coach: Pick<Draft, "name" | "pronouns">;
  readonly isCutting: boolean;
  readonly problem: string | undefined;
  readonly onCut: (part: Part) => void;
  readonly onFile: (file: File) => void;
  readonly onClose: () => void;
}

/** Which square part of a photo the coach's picture is. */
export function CutDialog({
  photo,
  coach,
  isCutting,
  problem,
  onCut,
  onFile,
  onClose,
}: CutDialogProps) {
  const { l10n } = useLocalization();
  const [part, setPart] = useState(() => firstPart(photo));
  const cancel = l10n.getString("dialog-cancel");
  return (
    <Dialog
      title={l10n.getString("photo-question")}
      closeLabel={cancel}
      onClose={onClose}
      footer={
        <>
          <span className="contents md:me-auto md:block">
            <PhotoFileButton isAnother onFile={onFile} />
          </span>
          <span className="max-md:hidden">
            <Button icon="close" label={cancel} onPress={onClose} />
          </span>
          <Button
            kind="main"
            icon="done"
            label={l10n.getString("photo-use")}
            onPress={() => onCut(part)}
            state={
              isCutting
                ? { status: "busy", label: l10n.getString("photo-cutting") }
                : { status: "ready" }
            }
          />
        </>
      }
    >
      <div className="grid items-start gap-4 md:grid-cols-[minmax(0,5fr)_minmax(0,3fr)] md:gap-6">
        <div className="flex min-w-0 flex-col gap-3">
          <p className="text-muted">{l10n.getString("photo-help")}</p>
          <PhotoSquare
            photo={photo}
            part={part}
            label={l10n.getString("photo-part")}
            onChange={setPart}
          />
          <PartControls photo={photo} part={part} onChange={setPart} />
          <div role="alert">
            {problem !== undefined && (
              <p className="flex items-start gap-2 font-semibold text-danger">
                <Icon name="warning" />
                {problem}
              </p>
            )}
          </div>
        </div>
        <InTheGame photo={photo} part={part} coach={coach} />
      </div>
    </Dialog>
  );
}

type InTheGameProps = Pick<CutDialogProps, "photo" | "coach"> & { readonly part: Part };

/** The part at a large size and as small as in a list. */
function InTheGame({ photo, part, coach }: InTheGameProps) {
  const { l10n } = useLocalization();
  const title = useId();
  const image = useImage(photo.preview);
  // The preview has fewer pixels than the photo.
  const scale = (image?.naturalWidth ?? photo.width) / photo.width;
  const shown = { left: part.left * scale, top: part.top * scale, side: part.side * scale };
  const pronouns = coach.pronouns ?? "they";
  return (
    <section aria-labelledby={title} className="flex min-w-0 flex-col gap-3">
      <h3 id={title} className="font-semibold">
        {l10n.getString("photo-in-game")}
      </h3>
      <div className="flex flex-wrap items-center gap-4 md:flex-col md:items-start">
        <PartPicture image={image} part={shown} size="page" />
        <div className="flex min-w-0 items-center gap-3">
          <PartPicture image={image} part={shown} size="list" />
          <div className="min-w-0 break-words">
            <p className="font-semibold">{coach.name.trim()}</p>
            <p className="text-muted">{l10n.getString("coach-job", { pronouns })}</p>
          </div>
        </div>
      </div>
      {photo.is_small && (
        <p className="flex items-start gap-2 text-muted">
          <Icon name="help" />
          {l10n.getString("photo-blurry", { width: photo.width, height: photo.height })}
        </p>
      )}
      <p className="text-muted">{l10n.getString("photo-copy")}</p>
    </section>
  );
}
