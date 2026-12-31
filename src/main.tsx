// SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/geist/wght.css";
import { App } from "./App";
import "./styles/index.css";

if (import.meta.env.MODE === "e2e") {
  const { answerCommands } = await import("./test/backend");
  answerCommands();
}

const root = document.getElementById("root");
if (!root) {
  throw new Error("index.html has no #root element");
}
// Every component on one page, for the browser tests. Never in a release.
const Page =
  import.meta.env.DEV && window.location.hash === "#gallery"
    ? (await import("./gallery/Gallery")).Gallery
    : App;

createRoot(root).render(
  <StrictMode>
    <Page />
  </StrictMode>,
);
