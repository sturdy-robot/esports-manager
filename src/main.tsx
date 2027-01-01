// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/geist/wght.css";
import { App } from "./App";
import { LowWindow } from "./components/LowWindow";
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
async function pageToShow() {
  if (import.meta.env.DEV && window.location.hash.startsWith("#gallery/shell")) {
    return (await import("./gallery/ShellGallery")).ShellGallery;
  }
  if (import.meta.env.DEV && window.location.hash === "#gallery") {
    return (await import("./gallery/Gallery")).Gallery;
  }
  return App;
}
const Page = await pageToShow();

createRoot(root).render(
  <StrictMode>
    <Page />
    <LowWindow />
  </StrictMode>,
);
