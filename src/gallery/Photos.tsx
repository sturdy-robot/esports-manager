// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Button } from "../components/ui/Button";
import { Dialog } from "../components/ui/Dialog";
import { PartPicture } from "../components/ui/PartPicture";
import { PhotoSquare } from "../components/ui/PhotoSquare";
import { useImage } from "../hooks/useImage";
import { firstPart } from "../lib/part";
import { photo } from "../test/picture";

const SIDES = { width: 480, height: 360, least: 128 };

/** A photo with the part to keep, and a dialog over the page. */
export function Photos() {
  const { l10n } = useLocalization();
  const [sample] = useState(() => ({
    ...SIDES,
    preview: photo(SIDES.width, SIDES.height),
    is_small: false,
  }));
  const [part, setPart] = useState(() => firstPart(SIDES));
  const [isOpen, setOpen] = useState(false);
  const image = useImage(sample.preview);
  const close = () => setOpen(false);
  const question = l10n.getString("photo-question");
  return (
    <div className="flex min-w-0 basis-full flex-col items-start gap-4">
      <div className="w-full max-w-md">
        <PhotoSquare
          photo={sample}
          part={part}
          label={l10n.getString("photo-part")}
          onChange={setPart}
        />
      </div>
      <PartPicture image={image} part={part} size="page" />
      <Button icon="continue" label={question} onPress={() => setOpen(true)} />
      {isOpen && (
        <Dialog
          title={question}
          closeLabel={l10n.getString("dialog-cancel")}
          onClose={close}
          footer={
            <Button kind="main" icon="done" label={l10n.getString("photo-use")} onPress={close} />
          }
        >
          <p>{l10n.getString("photo-help")}</p>
        </Dialog>
      )}
    </div>
  );
}
