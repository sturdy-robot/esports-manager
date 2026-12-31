// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

const SQUARE =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M0 0h8v8H0z" fill="#4cc2f7"/></svg>';

/** A picture that any player can have: a square of one colour. */
export const PICTURE = `data:image/svg+xml,${encodeURIComponent(SQUARE)}`;

/** Black and white columns, one pixel wide. From far away they are grey. */
export function largePicture(): string {
  const canvas = document.createElement("canvas");
  canvas.width = 512;
  canvas.height = 512;
  const context = canvas.getContext("2d");
  for (let column = 0; column < canvas.width; column += 1) {
    if (context) {
      context.fillStyle = column % 2 === 0 ? "#000" : "#fff";
      context.fillRect(column, 0, 1, canvas.height);
    }
  }
  return canvas.toDataURL();
}

/** Grey with a lighter circle in the middle, so a part of it is easy to tell. */
export function photo(width: number, height: number): string {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (context) {
    context.fillStyle = "#4a6572";
    context.fillRect(0, 0, width, height);
    context.fillStyle = "#e8c39e";
    context.arc(width / 2, height / 2, Math.min(width, height) / 4, 0, 2 * Math.PI);
    context.fill();
  }
  return canvas.toDataURL();
}
