// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { Button } from "./Button";
import { Icon } from "./Icon";

interface StateProps {
  readonly title: string;
  readonly help: string;
}

/** Nothing here yet, or nothing found. The help says what to do next. */
export function EmptyState({ title, help }: StateProps) {
  return (
    <div className="flex flex-col gap-1 py-3">
      <p className="font-semibold">{title}</p>
      <p className="text-muted">{help}</p>
    </div>
  );
}

/** Data on its way, in about the space that it will need. */
export function LoadingState({ rows }: { readonly rows: number }) {
  const { l10n } = useLocalization();
  return (
    <div role="status" className="flex flex-col gap-3 py-3">
      <p className="text-muted">{l10n.getString("app-loading")}</p>
      {Array.from({ length: rows }, (_, row) => `row-${row}`).map((row) => (
        <span key={row} aria-hidden="true" className="h-8 bg-active" />
      ))}
    </div>
  );
}

/** Something failed. The help says what is safe. */
export function ErrorState({
  title,
  help,
  onRetry,
}: StateProps & { readonly onRetry: () => void }) {
  const { l10n } = useLocalization();
  return (
    <div role="alert" className="flex flex-col items-start gap-3 py-3">
      <div className="flex gap-2">
        <span className="text-danger">
          <Icon name="warning" />
        </span>
        <div className="min-w-0 break-words">
          <p className="font-semibold">{title}</p>
          <p className="text-muted">{help}</p>
        </div>
      </div>
      <Button label={l10n.getString("state-retry")} icon="retry" onPress={onRetry} />
    </div>
  );
}
