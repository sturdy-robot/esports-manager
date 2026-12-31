// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { Checkbox } from "../components/ui/Checkbox";
import { NumberField } from "../components/ui/NumberField";
import { RadioGroup } from "../components/ui/RadioGroup";
import { SegmentedChoice } from "../components/ui/SegmentedChoice";
import { Setting } from "../components/ui/Setting";
import { Slider } from "../components/ui/Slider";
import { Switch } from "../components/ui/Switch";
import { TextField } from "../components/ui/TextField";

export function Fields() {
  return (
    <div className="grid basis-full gap-6 md:grid-cols-2">
      <Texts />
      <Numbers />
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

const BUDGET = 23_500;

function Numbers() {
  const { l10n } = useLocalization();
  const [salary, setSalary] = useState<number | undefined>(16_000);
  const [length, setLength] = useState<number | undefined>(2);
  return (
    <>
      <NumberField
        label={l10n.getString("gallery-salary")}
        help={l10n.getString("gallery-salary-help", { most: BUDGET })}
        value={salary}
        onChange={setSalary}
        least={0}
        most={BUDGET}
        step={500}
        format={(amount) => l10n.getString("gallery-salary-value", { amount })}
      />
      <NumberField
        label={l10n.getString("gallery-length")}
        help={l10n.getString("gallery-length-help")}
        value={length}
        onChange={setLength}
        least={1}
        most={3}
        format={(count) => l10n.getString("gallery-length-value", { count })}
      />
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
  const [size, setSize] = useState(500);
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
      <p id="gallery-size">{l10n.getString("photo-size")}</p>
      <Slider
        labelledBy="gallery-size"
        value={size}
        least={128}
        most={960}
        valueText={l10n.getString("photo-pixels", { side: size })}
        onChange={setSize}
      />
    </div>
  );
}
