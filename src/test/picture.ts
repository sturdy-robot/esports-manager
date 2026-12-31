// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

const SQUARE =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M0 0h8v8H0z" fill="#4cc2f7"/></svg>';

/** A picture that any player can have: a square of one colour. */
export const PICTURE = `data:image/svg+xml,${encodeURIComponent(SQUARE)}`;
