// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Tabs as Radix } from "radix-ui";
import type { ReactNode } from "react";

interface Tab {
  readonly value: string;
  readonly label: string;
}

interface TabsProps {
  /** What the tabs are parts of. */
  readonly label: string;
  readonly tabs: readonly Tab[];
  readonly value: string;
  readonly onChange: (value: string) => void;
  /** What the chosen tab shows. */
  readonly children: ReactNode;
}

/** Parts of one thing. They wrap when the labels are long. */
export function Tabs({ label, tabs, value, onChange, children }: TabsProps) {
  return (
    <Radix.Root value={value} onValueChange={onChange} className="flex min-w-0 flex-col gap-4">
      <Radix.List aria-label={label} className="flex flex-wrap border-divider border-b">
        {tabs.map((tab) => (
          <Radix.Trigger
            key={tab.value}
            value={tab.value}
            className="min-h-11 max-w-full select-none break-words border-transparent border-b-3 px-3 pt-0.75 font-medium text-muted hover:bg-active hover:text-primary data-[state=active]:border-link data-[state=active]:font-semibold data-[state=active]:text-primary md:px-4.5"
          >
            {tab.label}
          </Radix.Trigger>
        ))}
      </Radix.List>
      <Radix.Content value={value} className="flex min-w-0 flex-col gap-4">
        {children}
      </Radix.Content>
    </Radix.Root>
  );
}
