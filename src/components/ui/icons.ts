// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

const STAR =
  "M12 4 L14.4 9 L19.8 9.7 L15.9 13.5 L16.8 18.9 L12 16.3 L7.2 18.9 L8.1 13.5 L4.2 9.7 L9.6 9 Z";

/**
 * Every icon, as a line drawn on a 24 by 24 grid. One icon has one meaning in
 * the whole game (docs/design/README.md).
 */
export const ICONS = {
  // Activities
  scrim: "M5 4 L18 17 M19 4 L6 17 M15 20 L20 15 M9 20 L4 15",
  strategy:
    "M4.5 4.5 L8.5 8.5 M8.5 4.5 L4.5 8.5 M17 20 A2.6 2.6 0 1 0 17 14.8 A2.6 2.6 0 0 0 17 20 M6 19.5 C6 13 14 15.5 14 8 M11 9.5 L14 6.5 L17 9.5",
  review: "M4 4 V20 H20 M7.5 15.5 L11 11 L14 13.5 L19 7",
  practice:
    "M12 20 A8 8 0 1 0 12 4 A8 8 0 0 0 12 20 M12 15 A3 3 0 1 0 12 9 A3 3 0 0 0 12 15 M12 2.5 V6 M12 18 V21.5 M2.5 12 H6 M18 12 H21.5",
  "solo-queue": "M8 3 V21 M16 3 V21 M8 7 H16 M8 12 H16 M8 17 H16",
  stream:
    "M12 13.5 A1.5 1.5 0 1 0 12 10.5 A1.5 1.5 0 0 0 12 13.5 M8 16 A5.6 5.6 0 0 1 8 8 M16 8 A5.6 5.6 0 0 1 16 16 M5 19 A9.9 9.9 0 0 1 5 5 M19 5 A9.9 9.9 0 0 1 19 19",
  rest: "M3 6 V19 M3 15.5 H21 V19 M21 15.5 V13 A3 3 0 0 0 18 10 H11 V15.5 M7 12.8 A1.8 1.8 0 1 0 7 9.2 A1.8 1.8 0 0 0 7 12.8",
  match:
    "M7 4 H17 V10 A5 5 0 0 1 7 10 Z M7 6 H3.8 C3.8 9.5 5 11 7.4 11 M17 6 H20.2 C20.2 9.5 19 11 16.6 11 M12 15 V19 M8 20 H16",
  // MOBA roles
  top: "M5 20 V5 H20 M10.5 10.5 H15.5 V15.5 H10.5 Z",
  jungle:
    "M12 21 V12 M12 16 C7 16 5 12 5 7 C9.5 7 12 10 12 14 M12 12.5 C12 8 15 5.5 19.5 5.5 C19.5 10 17 12.5 12 12.5",
  mid: "M4.5 19.5 L19.5 4.5 M5 11 V5 H11 M19 13 V19 H13",
  bot: "M4 19 H19 V4 M8.5 8.5 H13.5 V13.5 H8.5 Z",
  // Any role that only a mod has
  role: "M5 5 H19 V19 H5 Z M12 11.5 V12.5",
  support: "M12 3.5 L19 6 V12 C19 16.5 16 19 12 20.5 C8 19 5 16.5 5 12 V6 Z M12 9 V15 M9 12 H15",
  // Places
  home: "M4 11 L12 4 L20 11 V20 H14.5 V14 H9.5 V20 H4 Z",
  inbox: "M4 13 L6.5 5 H17.5 L20 13 V19 H4 Z M4 13 H9 L10.5 15.5 H13.5 L15 13 H20",
  news: "M4 5 H17 V19 H6 A2 2 0 0 1 4 17 Z M17 9 H20 V17 A2 2 0 0 1 18 19 M7.5 9 H13.5 M7.5 12.5 H13.5 M7.5 16 H11",
  squad:
    "M9 11.5 A3.6 3.6 0 1 0 9 4.3 A3.6 3.6 0 0 0 9 11.5 M2.5 20 C2.5 13 15.5 13 15.5 20 M16 11.2 A3 3 0 1 0 15.2 5.2 M17.6 14.4 C20 15 21.5 17 21.5 20",
  "practice-plan": "M4 6 H20 V20 H4 Z M4 10.5 H20 M8.5 3.5 V7.5 M15.5 3.5 V7.5",
  staff: "M12 11 A3.6 3.6 0 1 0 12 3.8 A3.6 3.6 0 0 0 12 11 M5 20 C5 12.6 19 12.6 19 20",
  talent: "M10.5 17 A6.5 6.5 0 1 0 10.5 4 A6.5 6.5 0 0 0 10.5 17 M15.3 15.3 L20 20",
  transfers: "M4 8.5 H19 M15.5 5 L19 8.5 L15.5 12 M20 15.5 H5 M8.5 12 L5 15.5 L8.5 19",
  leagues: "M4 6 H9 V11 H14 M4 16 H9 V11 M14 11 H20",
  finances:
    "M3.5 7 H20.5 V18 H3.5 Z M12 15 A2.5 2.5 0 1 0 12 10 A2.5 2.5 0 0 0 12 15 M6.5 10.5 V14.5 M17.5 10.5 V14.5",
  meta: "M7 5 H17 L21 10 L12 20 L3 10 Z M3 10 H21 M9 10 L12 20 L15 10",
  champions: "M5 12 A7 7 0 0 1 19 12 V19.5 H14.5 V13 H9.5 V19.5 H5 Z M12 5 V9.5",
  settings:
    "M10.4 5.2 L10.7 2.8 L13.3 2.8 L13.6 5.2 L15.7 6.1 L17.6 4.6 L19.4 6.4 L17.9 8.3 L18.8 10.4 L21.2 10.7 L21.2 13.3 L18.8 13.6 L17.9 15.7 L19.4 17.6 L17.6 19.4 L15.7 17.9 L13.6 18.8 L13.3 21.2 L10.7 21.2 L10.4 18.8 L8.3 17.9 L6.4 19.4 L4.6 17.6 L6.1 15.7 L5.2 13.6 L2.8 13.3 L2.8 10.7 L5.2 10.4 L6.1 8.3 L4.6 6.4 L6.4 4.6 L8.3 6.1 Z M12 9 A3 3 0 1 1 12 15 A3 3 0 1 1 12 9",
  // Answers in a talk
  listen:
    "M7 9.5 A5 5 0 0 1 17 9.5 C17 13 13.5 13.5 13.5 17 A3 3 0 0 1 8 18.3 M9.8 10 A2.3 2.3 0 0 1 14.2 10 C14.2 11.6 12.2 11.9 12 13.5",
  encourage:
    "M7 11 V20 H4 V11 Z M7 11 L11 4 C13 4 13.6 5.5 13.2 7 L12.6 9.5 H18 A2 2 0 0 1 20 12 L18.6 18 A2.5 2.5 0 0 1 16.2 20 H7",
  "be-direct": "M4 5 H20 V16 H11 L7 20 V16 H4 Z M12 8 V11 M12 13.4 V13.6",
  "demand-more": "M6 12 L12 6 L18 12 M6 18 L12 12 L18 18",
  // Actions
  continue: "M5 12 H19 M13.5 6.5 L19 12 L13.5 17.5",
  talk: "M4 5 H20 V16 H11 L7 20 V16 H4 Z",
  contract: "M6 3.5 H15 L19 7.5 V20.5 H6 Z M9.5 11 H15.5 M9.5 15 H15.5",
  edit: "M4 20 L5 15.5 L16 4.5 L19.5 8 L8.5 19 Z M13.5 7 L17 10.5",
  skip: "M5 6 L11 12 L5 18 M12 6 L18 12 L12 18 M20.5 6 V18",
  release:
    "M10 11 A3.5 3.5 0 1 0 10 4 A3.5 3.5 0 0 0 10 11 M3.5 20 C3.5 16 6 14 10 14 C14 14 16.5 16 16.5 20 M16 9 H21.5",
  compare: "M12 3.5 V20.5 M4 8 H9 M4 12 H9 M4 16 H7 M15 8 H20 M15 12 H18 M15 16 H20",
  filter: "M4 6 H20 M7 12 H17 M10 18 H14",
  add: "M12 5 V19 M5 12 H19",
  "remove-one": "M5 12 H19",
  done: "M5 12.5 L10 17.5 L19.5 7",
  close: "M6 6 L18 18 M18 6 L6 18",
  retry: "M19.5 12 A7.5 7.5 0 1 1 17 6.4 M17.5 3 V7 H13.5",
  more: "M5 12 H5.4 M11.8 12 H12.2 M18.6 12 H19",
  back: "M19 12 H5 M10.5 6.5 L5 12 L10.5 17.5",
  open: "M9.5 6 L15.5 12 L9.5 18",
  expand: "M6 9.5 L12 15.5 L18 9.5",
  collapse: "M6 14.5 L12 8.5 L18 14.5",
  sidebar: "M4 5 H20 V19 H4 Z M9.5 5 V19",
  menu: "M5 7 H19 M5 12 H19 M5 17 H19",
  resume: "M7 4.5 L19 12 L7 19.5 Z",
  quit: "M13 4 H5 V20 H13 M10 12 H20 M16.5 8.5 L20 12 L16.5 15.5",
  // Signals
  warning: "M12 4 L21 20 H3 Z M12 10 V14.5 M12 17 V17.4",
  help: "M12 21 A9 9 0 1 0 12 3 A9 9 0 0 0 12 21 M12 11 V16 M12 7.8 V8",
  locked: "M6 11 H18 V20 H6 Z M8.5 11 V8 A3.5 3.5 0 0 1 15.5 8 V11",
  busy: "M12 3.5 A8.5 8.5 0 1 1 3.5 12",
  // Form
  flame:
    "M12 3 C13 7 18 9 18 14.5 A6 6 0 0 1 6 14.5 C6 12 7.5 10.5 8.5 9 C9.3 10.4 10.2 11 11 11 C11.6 8.5 11.2 6 12 3 Z",
  snowflake:
    "M12 3 V21 M4.2 7.5 L19.8 16.5 M19.8 7.5 L4.2 16.5 M9.5 4.5 L12 7 L14.5 4.5 M9.5 19.5 L12 17 L14.5 19.5",
  steady: "M12 20 A8 8 0 1 0 12 4 A8 8 0 0 0 12 20 M8 12 H16",
  // Match performance
  skull:
    "M12 3.5 C7.5 3.5 4.5 6.8 4.5 10.8 C4.5 13.4 5.7 15.3 7.5 16.4 V20 H16.5 V16.4 C18.3 15.3 19.5 13.4 19.5 10.8 C19.5 6.8 16.5 3.5 12 3.5 Z M10.5 20 V17.5 M13.5 20 V17.5 M9 11 V11.6 M15 11 V11.6",
  "star-crossed": `${STAR} M4 3.5 L20 20.5`,
  star: STAR,
  "star-half": STAR,
  "star-full": STAR,
  crown: "M4 7.5 L8.3 11.5 L12 5 L15.7 11.5 L20 7.5 L18.5 18.5 H5.5 Z",
  // Views
  list: "M9 6.5 H20 M9 12 H20 M9 17.5 H20 M4.5 6.5 H5 M4.5 12 H5 M4.5 17.5 H5",
  cards:
    "M4 4.5 H10.5 V10.5 H4 Z M13.5 4.5 H20 V10.5 H13.5 Z M4 13.5 H10.5 V19.5 H4 Z M13.5 13.5 H20 V19.5 H13.5 Z",
  // Themes
  light:
    "M12 16 A4 4 0 1 0 12 8 A4 4 0 0 0 12 16 M12 2.8 V5 M12 19 V21.2 M2.8 12 H5 M19 12 H21.2 M5.5 5.5 L7 7 M17 17 L18.5 18.5 M18.5 5.5 L17 7 M7 17 L5.5 18.5",
  dark: "M19.5 14.2 A8 8 0 1 1 9.8 4.5 A6.4 6.4 0 0 0 19.5 14.2 Z",
} as const;

export type IconName = keyof typeof ICONS;

/** The solid part of the icons that have one, drawn under the line. */
export const FILLS: Partial<Record<IconName, string>> = {
  "star-half": "M12 4 L9.6 9 L4.2 9.7 L8.1 13.5 L7.2 18.9 L12 16.3 Z",
  "star-full": STAR,
};
