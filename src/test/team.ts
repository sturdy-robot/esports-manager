// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import type { TeamSummary } from "../bindings";

const LOGO = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40">
  <path fill="#e9e4da" d="M0 0h40v40H0z"/>
  <path fill="#23262b" d="M5 13h30L20 32z"/>
</svg>`;

/** A team for pages and tests that have no world. */
export const TEAM: TeamSummary = { id: "team:jacare", name: "Jacaré Esports", logo: LOGO };
