// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { useState } from "react";
import { BackLink } from "../components/ui/BackLink";
import { ChoiceCards } from "../components/ui/ChoiceCards";
import { CoachPicture } from "../components/ui/CoachPicture";
import { Crest } from "../components/ui/Crest";
import { DetailList } from "../components/ui/DetailList";
import { PicturePicker } from "../components/ui/PicturePicker";
import { Steps } from "../components/ui/Steps";
import { Tabs } from "../components/ui/Tabs";
import { TEAM } from "../test/team";

const PICTURES = ["picture:coach_1", "picture:coach_2", "picture:silhouette_1"];

/** What the user chooses by looking, and where they are in a task. */
export function Choices() {
  const { l10n } = useLocalization();
  const [step, setStep] = useState(1);
  const [tab, setTab] = useState("won");
  const [picture, setPicture] = useState("picture:coach_1");
  const [team, setTeam] = useState("ours");
  const ovr = l10n.getString("player-ovr");
  return (
    <div className="flex min-w-0 basis-full flex-col gap-6">
      <BackLink label={l10n.getString("place-tournaments")} href="#gallery" />
      <Tabs
        label={l10n.getString("place-tournaments")}
        value={tab}
        onChange={setTab}
        tabs={[
          { value: "won", label: l10n.getString("result-won") },
          { value: "lost", label: l10n.getString("result-lost") },
        ]}
      >
        <p>{l10n.getString(tab === "won" ? "result-won" : "result-lost")}</p>
      </Tabs>
      <Steps
        label={l10n.getString("new-steps")}
        names={[
          l10n.getString("new-world"),
          l10n.getString("new-coach"),
          l10n.getString("new-team"),
        ]}
        current={step}
        onReturn={setStep}
      />
      <PicturePicker
        label={l10n.getString("new-coach-picture")}
        value={picture}
        onChange={setPicture}
        options={PICTURES.map((id, place) => ({
          value: id,
          name: l10n.getString("picture-silhouette", { number: String(place + 1) }),
          picture: <CoachPicture picture={{ drawn: id }} size="choice" />,
        }))}
      />
      <ChoiceCards
        label={l10n.getString("new-team")}
        value={team}
        onChange={setTeam}
        options={[
          {
            value: "ours",
            picture: <Crest logo={TEAM.logo} size="small" />,
            title: TEAM.name,
            fact: { name: ovr, value: l10n.getString("ovr-range", { least: 79, most: 83 }) },
          },
          {
            value: "none",
            picture: <Crest logo={null} size="small" />,
            title: l10n.getString("new-team-unemployed"),
            children: l10n.getString("menu-soon"),
            isUnavailable: true,
          },
        ]}
      />
      <DetailList
        details={[
          { name: l10n.getString("new-world-licence"), value: l10n.getString("menu-soon") },
        ]}
      />
    </div>
  );
}
