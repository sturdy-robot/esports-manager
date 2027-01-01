// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { useLocalization } from "@fluent/react";
import { Button } from "../../components/ui/Button";
import type { SaveFiles } from "./useSaveFiles";

interface ImportButtonProps {
  readonly files: SaveFiles;
  readonly label: string;
}

export function ImportButton({ files, label }: ImportButtonProps) {
  const { l10n } = useLocalization();
  return (
    <Button
      icon="import"
      label={label}
      onPress={files.importSave}
      state={
        files.isImporting
          ? { status: "busy", label: l10n.getString("save-importing") }
          : { status: "ready" }
      }
    />
  );
}
