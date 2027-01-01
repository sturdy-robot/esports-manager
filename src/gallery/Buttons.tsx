// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Banner } from "../components/ui/Banner";
import { Button } from "../components/ui/Button";
import { IconButton } from "../components/ui/IconButton";
import { Note } from "../components/ui/Note";
import { Questions } from "./Questions";

export function Buttons() {
  const { l10n } = useLocalization();
  const [count, setCount] = useState(0);
  const press = () => setCount((before) => before + 1);
  return (
    <>
      <Button
        kind="main"
        icon="continue"
        label={l10n.getString("gallery-continue")}
        onPress={press}
      />
      <Button
        kind="card"
        icon="strategy"
        label={l10n.getString("gallery-prepare")}
        onPress={press}
      />
      <Button icon="review" label={l10n.getString("gallery-review")} onPress={press} />
      <Button kind="quiet" icon="skip" label={l10n.getString("gallery-skip")} onPress={press} />
      <Questions />
      <Button
        icon="contract"
        label={l10n.getString("gallery-prepare")}
        state={{ status: "busy", label: l10n.getString("gallery-sending") }}
        onPress={press}
      />
      <Button
        icon="talent"
        label={l10n.getString("gallery-tryout")}
        state={{ status: "unavailable", reason: l10n.getString("gallery-tryout-running") }}
        onPress={press}
      />
      <IconButton icon="more" label={l10n.getString("gallery-more")} onPress={press} />
      <IconButton isUnavailable icon="discord" label={l10n.getString("menu-discord-soon")} />
      <div className="flex min-w-0 basis-full flex-col gap-3">
        <Banner
          kind="warning"
          title={l10n.getString("gallery-short")}
          help={l10n.getString("gallery-short-help")}
          action={{ label: l10n.getString("gallery-change"), icon: "edit", onPress: press }}
        />
        <Banner
          kind="error"
          title={l10n.getString("gallery-save-failed")}
          help={l10n.getString("gallery-save-help")}
          action={{ label: l10n.getString("state-retry"), icon: "retry", onPress: press }}
        />
        <Note kind="done" text={l10n.getString("gallery-note")} />
        <Note kind="error" text={l10n.getString("gallery-note-failed")} />
      </div>
      <p role="status" className="basis-full">
        {l10n.getString("gallery-pressed", { count })}
      </p>
    </>
  );
}
