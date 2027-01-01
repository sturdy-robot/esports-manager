// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Button } from "../components/ui/Button";
import { Question } from "../components/ui/Question";

/** A question about something that can't be undone. */
export function Questions() {
  const { l10n } = useLocalization();
  const [isOpen, setOpen] = useState(false);
  const close = () => setOpen(false);
  const release = l10n.getString("gallery-release");
  return (
    <>
      <Button kind="danger" icon="release" label={release} onPress={() => setOpen(true)} />
      {isOpen && (
        <Question
          isWarning
          title={l10n.getString("gallery-release-question")}
          help={l10n.getString("gallery-release-help")}
          onClose={close}
          footer={
            <>
              <Button icon="close" label={l10n.getString("save-keep")} onPress={close} />
              <Button kind="destroy" icon="release" label={release} onPress={close} />
            </>
          }
        />
      )}
    </>
  );
}
