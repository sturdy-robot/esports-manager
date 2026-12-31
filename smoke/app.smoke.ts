// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** Starts the real desktop app and checks that React and Rust can talk. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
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

async function checkHome(): Promise<void> {
  const app = await remote({
    hostname: "127.0.0.1",
    port: PORT,
    logLevel: "warn",
    capabilities: { "tauri:options": { application } } as WebdriverIO.Capabilities,
  });
  try {
    // The version comes from Rust, so this fails if a command can't get through.
    const version = app.$("p*=0.0.0");
    await version.waitForDisplayed({ timeout: 20_000 });
    console.log(`the desktop app shows "${await version.getText()}"`);
    // These come from the files of the sample package.
    await app.$("button*=Resume").click();
    const player = app.$("span=Pavio");
    await player.waitForDisplayed({ timeout: 20_000 });
    console.log(`the squad has "${await player.getText()}"`);
  } finally {
    await app.deleteSession();
  }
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
  await checkHome();
  checkFolders();
} finally {
  const stopped = once(driver, "exit");
  driver.kill();
  await stopped;
  // The web view closes a moment after the app, and still writes there.
  rmSync(home, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 });
}
