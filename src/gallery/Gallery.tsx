// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { LocalizationProvider, useLocalization } from "@fluent/react";
import { type ReactNode, useId } from "react";
import { LanguageSelect } from "../components/LanguageSelect";
import { ThemeSwitch } from "../components/ThemeSwitch";
import { FORM_LEVELS, Form } from "../components/ui/Form";
import { Icon } from "../components/ui/Icon";
import { ICONS, type IconName } from "../components/ui/icons";
import { MORALE_LEVELS, Morale } from "../components/ui/Morale";
import { NameTips } from "../components/ui/NameTip";
import { PageHeader } from "../components/ui/PageHeader";
import { PERFORMANCE_MARKS, Performance } from "../components/ui/Performance";
import { LastFive, RESULTS, Result } from "../components/ui/Result";
import { useLanguage } from "../hooks/useLanguage";
import { Buttons } from "./Buttons";
import { Fields } from "./Fields";
import { Lists } from "./Lists";
import { galleryMessagesFor } from "./messages";

/** Every shared component on one page, for the browser tests and for us. */
export function Gallery() {
  const { language, setLanguage, l10n } = useLanguage(() => "en", galleryMessagesFor);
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
  return (
    <main className="mx-auto flex max-w-5xl flex-col gap-8 p-6">
      <PageHeader title={l10n.getString("gallery-title")}>
        <ThemeSwitch />
      </PageHeader>
      <LanguageSelect language={language} onChange={onLanguageChange} />
      <Group title={l10n.getString("gallery-buttons")}>
        <Buttons />
      </Group>
      <Group title={l10n.getString("gallery-fields")}>
        <Fields />
      </Group>
      <Group title={l10n.getString("gallery-lists")}>
        <Lists />
      </Group>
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
  const id = useId();
  return (
    <section aria-labelledby={id} className="flex flex-col gap-4 bg-raised p-5">
      <h2 id={id} className="font-semibold text-card">
        {title}
      </h2>
      <div className="flex flex-wrap items-start gap-4">{children}</div>
    </section>
  );
}
