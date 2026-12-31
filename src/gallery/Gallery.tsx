// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider, useLocalization } from "@fluent/react";
import { type ReactNode, useState } from "react";
import type { OvrLook, ThemeChoice } from "../bindings";
import { LanguageSetting } from "../components/LanguageSetting";
import { ThemeSwitch } from "../components/ThemeSwitch";
import { Card } from "../components/ui/Card";
import { FORM_LEVELS, Form } from "../components/ui/Form";
import { Icon } from "../components/ui/Icon";
import { ICONS, type IconName } from "../components/ui/icons";
import { MORALE_LEVELS, Morale } from "../components/ui/Morale";
import { NameTips } from "../components/ui/NameTip";
import { OvrLookContext } from "../components/ui/Ovr";
import { PageHeader } from "../components/ui/PageHeader";
import { PERFORMANCE_MARKS, Performance } from "../components/ui/Performance";
import { LastFive, RESULTS, Result } from "../components/ui/Result";
import { useLanguage } from "../hooks/useLanguage";
import { useTheme } from "../hooks/useTheme";
import { otherTheme } from "../lib/theme";
import { Buttons } from "./Buttons";
import { Choices } from "./Choices";
import { Fields } from "./Fields";
import { Lists } from "./Lists";
import { galleryMessagesFor } from "./messages";
import { Ovrs } from "./Ovrs";
import { People } from "./People";
import { Photos } from "./Photos";

/** Every shared component on one page, for the browser tests and for us. */
export function Gallery() {
  const [language, setLanguage] = useState("en");
  const l10n = useLanguage(language, galleryMessagesFor);
  return (
    <LocalizationProvider l10n={l10n}>
      <NameTips>
        <Samples language={language} onLanguageChange={setLanguage} />
      </NameTips>
    </LocalizationProvider>
  );
}

interface SamplesProps {
  readonly language: string;
  readonly onLanguageChange: (tag: string) => void;
}

function Samples({ language, onLanguageChange }: SamplesProps) {
  const { l10n } = useLocalization();
  const [choice, setChoice] = useState<ThemeChoice>("system");
  const theme = useTheme(choice);
  const [ovrLook, setOvrLook] = useState<OvrLook>("numbers");
  return (
    <main className="mx-auto flex max-w-5xl flex-col gap-8 p-6">
      <PageHeader title={l10n.getString("gallery-title")}>
        <ThemeSwitch theme={theme} onSwitch={() => setChoice(otherTheme(theme))} />
      </PageHeader>
      <LanguageSetting language={language} onChange={onLanguageChange} />
      <Group title={l10n.getString("gallery-buttons")}>
        <Buttons />
      </Group>
      <Group title={l10n.getString("gallery-fields")}>
        <Fields />
      </Group>
      <Group title={l10n.getString("gallery-choices")}>
        <Choices />
        <Photos />
      </Group>
      <Group title={l10n.getString("gallery-lists")}>
        <Lists />
      </Group>
      <OvrLookContext value={ovrLook}>
        <People />
        <Group title={l10n.getString("player-ovr")}>
          <Ovrs look={ovrLook} onLookChange={setOvrLook} />
        </Group>
      </OvrLookContext>
      <Group title={l10n.getString("gallery-morale")}>
        {MORALE_LEVELS.map((level) => (
          <Morale key={level} level={level} showWord />
        ))}
        {MORALE_LEVELS.map((level) => (
          <Morale key={level} level={level} />
        ))}
      </Group>
      <Group title={l10n.getString("gallery-form")}>
        {FORM_LEVELS.map((level) => (
          <Form key={level} level={level} showWord />
        ))}
        {FORM_LEVELS.map((level) => (
          <Form key={level} level={level} />
        ))}
      </Group>
      <Group title={l10n.getString("gallery-performance")}>
        {PERFORMANCE_MARKS.map((mark) => (
          <Performance key={mark} mark={mark} showWord />
        ))}
        {PERFORMANCE_MARKS.map((mark) => (
          <Performance key={mark} mark={mark} />
        ))}
      </Group>
      <Group title={l10n.getString("gallery-results")}>
        {RESULTS.map((result) => (
          <Result key={result} result={result} showWord />
        ))}
        {RESULTS.map((result) => (
          <Result key={result} result={result} />
        ))}
        <LastFive results={["won", "won", "won", "drawn", "lost"]} />
      </Group>
      <Group title={l10n.getString("gallery-icons")}>
        {(Object.keys(ICONS) as IconName[]).map((name) => (
          <Icon key={name} name={name} size="large" />
        ))}
      </Group>
    </main>
  );
}

function Group({ title, children }: { readonly title: string; readonly children: ReactNode }) {
  return (
    <Card title={title}>
      <div className="flex flex-wrap items-start gap-4">{children}</div>
    </Card>
  );
}
