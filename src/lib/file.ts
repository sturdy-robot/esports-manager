// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** The content of a file, in base64. Fails if the file is gone or can't be read. */
export function toBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(reader.error);
    reader.onload = () => {
      // It starts with the kind of file, which the system takes from the name.
      const [, content = ""] = String(reader.result).split(",");
      resolve(content);
    };
    reader.readAsDataURL(file);
  });
}
