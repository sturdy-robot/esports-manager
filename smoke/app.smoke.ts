// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** Starts the real desktop app and checks that React and Rust can talk. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { remote } from "webdriverio";

const PORT = 4444;
const ATTEMPTS = 50;
const binary = process.platform === "win32" ? "esports-manager.exe" : "esports-manager";
const application = join(import.meta.dirname, "../target/debug", binary);

async function waitForDriver(): Promise<void> {
  for (let attempt = 0; attempt < ATTEMPTS; attempt += 1) {
    const ready = await fetch(`http://127.0.0.1:${PORT}/status`).catch(() => undefined);
    if (ready) {
      return;
    }
    await sleep(200);
  }
  throw new Error("tauri-driver did not start");
}

/** Starts the game in a new session. */
function openGame(): Promise<WebdriverIO.Browser> {
  return remote({
    hostname: "127.0.0.1",
    port: PORT,
    logLevel: "warn",
    capabilities: { "tauri:options": { application } } as WebdriverIO.Capabilities,
  });
}

/** Runs `check` in a new session of the game, and then closes the game. */
async function withGame(check: (app: WebdriverIO.Browser) => Promise<void>): Promise<void> {
  const app = await openGame();
  try {
    // The version comes from Rust, so this fails if a command can't get through.
    const version = app.$("p*=0.0.0");
    await version.waitForDisplayed({ timeout: 20_000 });
    console.log(`the desktop app shows "${await version.getText()}"`);
    await check(app);
  } finally {
    await app.deleteSession();
  }
}

/** These come from the files of the sample package. */
async function checkSquad(app: WebdriverIO.Browser): Promise<void> {
  await app.$("button*=Resume").click();
  const player = app.$("span=Pavio");
  await player.waitForDisplayed({ timeout: 20_000 });
  console.log(`the squad has "${await player.getText()}"`);
  // Only the real app has the rules that say which pictures may load.
  await app.waitUntil(() =>
    app.execute(() => {
      const logo = document.querySelector<HTMLImageElement>("header img");
      return logo !== null && logo.naturalWidth > 0;
    }),
  );
  console.log("the team has its logo");
}

const theme = (app: WebdriverIO.Browser) => app.$("html").getAttribute("data-theme");

/** Chooses the theme that the system doesn't have, and returns it. */
async function chooseOtherTheme(app: WebdriverIO.Browser): Promise<string> {
  const other = (await theme(app)) === "dark" ? "light" : "dark";
  await app.$(`button[aria-label="Use ${other} colours"]`).click();
  await app.waitUntil(async () => (await theme(app)) === other);
  const file = join(data, "settings.ron");
  await app.waitUntil(() => existsSync(file) && readFileSync(file, "utf8").includes(other));
  return other;
}

/** spec: SETT-001 */
async function checkRestart(chosen: string): Promise<void> {
  await withGame(async (app) => {
    if ((await theme(app)) !== chosen) {
      throw new Error(`the game forgot the ${chosen} theme`);
    }
    console.log(`the game remembers the ${chosen} theme after a restart`);
  });
}

/** Only the real app shows that the page may close its window. */
async function checkQuit(): Promise<void> {
  const app = await openGame();
  const button = await app.$("button*=Quit").getElement();
  await button.waitForDisplayed({ timeout: 20_000 });
  // The game closes before a normal click gets its answer.
  await app.execute((quit) => {
    window.setTimeout(() => quit.click(), 200);
  }, button);
  for (let attempt = 0; attempt < ATTEMPTS; attempt += 1) {
    const isOpen = await app.getTitle().then(
      () => true,
      () => false,
    );
    if (!isOpen) {
      console.log("Quit closes the game");
      return;
    }
    await sleep(200);
  }
  throw new Error("the game is still open after Quit");
}

/** Linux libraries share these between programs, and only they write there. */
const SHARED = /^(dconf|fontconfig|gstreamer-1\.0|ibus|mesa_shader_cache.*|pulse)$/;

/** Everything the game writes goes in its data folder (ADR 0009). */
function checkFolders(): void {
  if (!existsSync(join(data, "webview"))) {
    throw new Error("the web view did not use the data folder");
  }
  const outside = existsSync(system) ? readdirSync(system) : [];
  const ours = outside.filter((name) => !SHARED.test(name));
  if (ours.length > 0) {
    throw new Error(`the game wrote outside its data folder: ${ours.join(", ")}`);
  }
  console.log("the game wrote only in its data folder");
}

/**
 * The web view closes a moment after the app, and still writes files.
 * `maxRetries` doesn't delete files that appear after it starts, so this starts over.
 */
async function removeHome(): Promise<void> {
  for (let attempt = 1; attempt < ATTEMPTS; attempt += 1) {
    try {
      rmSync(home, { recursive: true, force: true });
      return;
    } catch {
      await sleep(200);
    }
  }
  rmSync(home, { recursive: true, force: true });
}

// Keeps the test out of the real user folders.
const home = mkdtempSync(join(tmpdir(), "esm-smoke-"));
const data = join(home, "data");
const system = join(home, "system");
const driver = spawn("tauri-driver", ["--port", String(PORT)], {
  stdio: "inherit",
  env: {
    ...process.env,
    ESM_DATA_DIR: data,
    HOME: system,
    XDG_DATA_HOME: system,
    XDG_CACHE_HOME: system,
    XDG_CONFIG_HOME: system,
  },
});
try {
  await waitForDriver();
  let chosen = "";
  await withGame(async (app) => {
    await checkSquad(app);
    chosen = await chooseOtherTheme(app);
  });
  await checkRestart(chosen);
  await checkQuit();
  checkFolders();
} finally {
  const stopped = once(driver, "exit");
  driver.kill();
  await stopped;
  await removeHome();
}
