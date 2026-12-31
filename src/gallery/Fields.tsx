// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Checkbox } from "../components/ui/Checkbox";
import { RadioGroup } from "../components/ui/RadioGroup";
import { SegmentedChoice } from "../components/ui/SegmentedChoice";
import { Setting } from "../components/ui/Setting";
import { Switch } from "../components/ui/Switch";
import { TextField } from "../components/ui/TextField";

export function Fields() {
  return (
    <div className="grid basis-full gap-6 md:grid-cols-2">
      <Texts />
      <News />
      <Start />
      <Settings />
    </div>
  );
}

function Texts() {
  const { l10n } = useLocalization();
  const [nickname, setNickname] = useState("");
  const [notes, setNotes] = useState("");
  const isShort = nickname.length === 1;
  return (
    <>
      <TextField
        label={l10n.getString("gallery-nickname")}
        help={l10n.getString("gallery-nickname-help")}
        error={isShort ? l10n.getString("gallery-nickname-short") : undefined}
        example={l10n.getString("gallery-nickname-example")}
        value={nickname}
        onChange={setNickname}
      />
      <TextField label={l10n.getString("gallery-notes")} value={notes} onChange={setNotes} isLong />
    </>
  );
}

function News() {
  const { l10n } = useLocalization();
  const [exhaustion, setExhaustion] = useState(true);
  const [transfers, setTransfers] = useState(false);
  const setAll = (checked: boolean) => {
    setExhaustion(checked);
    setTransfers(checked);
  };
  return (
    <div>
      <Checkbox
        label={l10n.getString("gallery-news-all")}
        checked={exhaustion === transfers ? exhaustion : "some"}
        onChange={setAll}
      />
      <Checkbox
        label={l10n.getString("gallery-news-exhaustion")}
        checked={exhaustion}
        onChange={setExhaustion}
      />
      <Checkbox
        label={l10n.getString("gallery-news-transfers")}
        checked={transfers}
        onChange={setTransfers}
      />
    </div>
  );
}

function Start() {
  const { l10n } = useLocalization();
  const [start, setStart] = useState<"january" | "november">("january");
  return (
    <RadioGroup
      label={l10n.getString("gallery-start")}
      value={start}
      onChange={setStart}
      options={[
        { value: "january", label: l10n.getString("gallery-start-january") },
        { value: "november", label: l10n.getString("gallery-start-november") },
      ]}
    />
  );
}

function Settings() {
  const { l10n } = useLocalization();
  const [speed, setSpeed] = useState<"slow" | "normal" | "fast">("normal");
  const [roles, setRoles] = useState(true);
  return (
    <div className="md:col-span-2">
      <Setting name={l10n.getString("gallery-speed")} help={l10n.getString("gallery-speed-help")}>
        {(words) => (
          <SegmentedChoice
            words={words}
            value={speed}
            onChange={setSpeed}
            options={[
              { value: "slow", label: l10n.getString("gallery-speed-slow") },
              { value: "normal", label: l10n.getString("gallery-speed-normal") },
              { value: "fast", label: l10n.getString("gallery-speed-fast") },
            ]}
          />
        )}
      </Setting>
      <Setting name={l10n.getString("gallery-role-words")}>
        {(words) => <Switch words={words} isOn={roles} onChange={setRoles} />}
      </Setting>
    </div>
  );
}
