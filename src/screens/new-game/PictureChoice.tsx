// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { coachPictureName } from "../../components/coachPictureName";
import { CoachPicture } from "../../components/ui/CoachPicture";
import { Icon } from "../../components/ui/Icon";
import { PicturePicker } from "../../components/ui/PicturePicker";
import { useOwnPhoto } from "../../hooks/useOwnPhoto";
import type { StepProps } from "./CoachStep";
import { CutDialog } from "./CutDialog";
import { PhotoFileButton, photoProblem } from "./PhotoFileButton";

const OWN = "own";

/** The coach's picture: the user's own, or one that comes with the game. */
export function PictureChoice({ offer, draft, onChange }: StepProps) {
  const { l10n } = useLocalization();
  const own = useOwnPhoto(offer.largest_photo, (address) =>
    onChange({ picture: { own: address }, ownPicture: address }),
  );
  const problem = own.problem && photoProblem(l10n, own.problem);
  const { ownPicture } = draft;
  const yours = ownPicture !== undefined && {
    value: OWN,
    name: l10n.getString("photo-yours"),
    picture: <CoachPicture picture={{ own: ownPicture }} size="choice" />,
  };
  const drawn = offer.pictures.map((id) => ({
    value: id,
    name: coachPictureName(l10n, id),
    picture: <CoachPicture picture={{ drawn: id }} size="choice" />,
  }));
  return (
    <>
      <PicturePicker
        label={l10n.getString("new-coach-picture")}
        value={draft.picture.drawn ?? OWN}
        onChange={(value) =>
          onChange({
            picture:
              value === OWN && ownPicture !== undefined ? { own: ownPicture } : { drawn: value },
          })
        }
        options={yours ? [yours, ...drawn] : drawn}
      >
        <div className="flex flex-col items-start gap-1">
          <PhotoFileButton
            isAnother={ownPicture !== undefined}
            isBusy={own.isOpening}
            onFile={own.open}
          />
          <FileNote
            help={l10n.getString("photo-kinds", { most: offer.largest_photo })}
            // The dialog shows it while it is open.
            problem={own.photo ? undefined : problem}
          />
        </div>
      </PicturePicker>
      {own.photo && (
        <CutDialog
          photo={own.photo}
          coach={draft}
          isCutting={own.isCutting}
          problem={problem}
          onCut={own.cut}
          onFile={own.open}
          onClose={own.close}
        />
      )}
    </>
  );
}

interface FileNoteProps {
  readonly help: string;
  readonly problem: string | undefined;
}

/** What a file can be, or what was wrong with the last one. */
function FileNote({ help, problem }: FileNoteProps) {
  return (
    <>
      {problem === undefined && <p className="text-muted">{help}</p>}
      <div aria-live="polite">
        {problem !== undefined && (
          <p className="flex items-start gap-2 font-semibold text-danger">
            <Icon name="warning" />
            <span className="min-w-0 break-words">{problem}</span>
          </p>
        )}
      </div>
    </>
  );
}
