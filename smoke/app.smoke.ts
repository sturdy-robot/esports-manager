// SPDX-FileCopyrightText: 2026 Sturdy Robot <admin@esportsmanager.net>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/** Starts the real desktop app and checks that React and Rust can talk. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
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

/** Only the real app has the whole list, which comes from Rust. */
async function checkCountries(app: WebdriverIO.Browser): Promise<void> {
  await app.$('input[role="combobox"]').click();
  await app.$("[role=listbox]").waitForDisplayed();
  const { count, wrong } = await app.execute(() => {
    const options = [...document.querySelectorAll("[role=option]")];
    const isWrong = (option: Element) =>
      !option.querySelector("img")?.getAttribute("src") ||
      /^[A-Z]{2}(-|$)/.test(option.textContent.trim());
    return {
      count: options.length,
      wrong: options.filter(isWrong).map((option) => option.textContent),
    };
  });
  if (count < 200 || wrong.length > 0) {
    throw new Error(`${count} countries, without a name or a flag: ${wrong.join(", ")}`);
  }
  console.log(`${count} countries have a name and a flag`);
}

/** The list moves while it filters, so a click can miss. The key can't. */
async function chooseCountry(app: WebdriverIO.Browser, name: string): Promise<void> {
  const field = app.$('input[role="combobox"]');
  await field.setValue(name);
  await app.waitUntil(async () => (await app.$$("[role=option]").length) === 1);
  await app.keys("Enter");
  await app.$("[role=listbox]").waitForDisplayed({ reverse: true });
  if ((await field.getValue()) !== name) {
    throw new Error(`the coach has no country after choosing ${name}`);
  }
}

/** spec: GAME-012 */
async function chooseOwnPicture(app: WebdriverIO.Browser): Promise<void> {
  const file = join(import.meta.dirname, "../src/assets/coaches/coach_7.webp");
  await app.$("input[type=file]").addValue(file);
  await app.$("h2=Which part of your picture?").waitForDisplayed({ timeout: 20_000 });
  await app.$('button[aria-label="Smaller"]').click();
  await app.$("button*=Use this part").click();
  // Only the real app has a picture that Rust cut.
  await app.waitUntil(() =>
    app.execute(() => {
      const own = document.querySelector('[aria-label="Your own picture"][aria-checked=true] img');
      return own instanceof HTMLImageElement && own.naturalWidth > 0;
    }),
  );
  console.log("the coach has a part of a file as their picture");
}

/** The choices come from the files of the world that comes with the game. */
async function startCareer(app: WebdriverIO.Browser): Promise<string> {
  const next = app.$("footer").$("button*=Next");
  await app.$("button*=New game").click();
  await app.$("h1=Which world?").waitForDisplayed({ timeout: 20_000 });
  await next.click();
  await app.$("h1=Who are you?").waitForDisplayed();
  await app.$('input[type="text"]:not([role])').setValue("Rafa Moraes");
  await app.$("label=She").click();
  await chooseOwnPicture(app);
  await checkCountries(app);
  await chooseCountry(app, "Brazil");
  await next.click();
  await app.$("h1=Which team?").waitForDisplayed();
  // The best team comes first.
  const team = await app.$("h2").getText();
  await next.click();
  await app.$("h1=When do you start?").waitForDisplayed();
  await app.$("footer").$("button*=Start").click();
  await app.$("h2=Next match").waitForDisplayed({ timeout: 20_000 });
  console.log(`a career starts with ${team}`);
  await checkSquad(app, team);
  return team;
}

async function checkSquad(app: WebdriverIO.Browser, team: string): Promise<void> {
  await app.$("header").$(`p=${team}`).waitForDisplayed({ timeout: 20_000 });
  await app.$("nav").$("a*=Squad").click();
  await app.$("h1=Squad").waitForDisplayed();
  // Only the real app has the rules that say which pictures may load.
  await app.waitUntil(() =>
    app.execute(() => {
      const logo = document.querySelector<HTMLImageElement>("header img");
      return logo !== null && logo.naturalWidth > 0;
    }),
  );
  console.log("the squad has its team and its logo");
  await checkPictures(app);
}

/** Every starter of the base world has a picture, beside their role. */
async function checkPictures(app: WebdriverIO.Browser): Promise<void> {
  await app.waitUntil(() =>
    app.execute(() => {
      const pictures = [...document.querySelectorAll<HTMLImageElement>("main img")];
      return pictures.length >= 5 && pictures.every((picture) => picture.naturalWidth > 0);
    }),
  );
  console.log("the players have their pictures");
}

/** The calendar of the user's league comes from the world, through the save. */
async function checkTournaments(app: WebdriverIO.Browser, team: string): Promise<void> {
  await app.$("nav").$("a*=Tournaments").click();
  await app.$("h1=Tournaments").waitForDisplayed();
  await app.$("//tr[contains(., 'your league')]//a").click();
  await app.$(`//table//th[contains(., '${team}')]`).waitForDisplayed();
  const teams = await app.$$("//table//tbody//th[@scope='row']").length;
  await app.$("button*=All match days").click();
  await app.$("button*=Table").waitForDisplayed();
  const days = await app.$$("main section ul").length;
  if (teams < 2 || days < teams - 1) {
    throw new Error(`the league has ${teams} teams and ${days} match days`);
  }
  console.log(`the league has ${teams} teams and ${days} match days`);
  await checkBracket(app);
}

/** spec: COMP-017. The names of its matches come from the shape in the world. */
async function checkBracket(app: WebdriverIO.Browser): Promise<void> {
  await app.$("[role=tablist]").$("button*=Playoffs").click();
  await app.$("h2=How it works").waitForDisplayed();
  const matches = await app.$$("[role=tabpanel] ol > li").length;
  const finals = await app.$$("//*[@role='tabpanel']//ol/li[contains(., 'Grand final')]").length;
  if (matches < 2 || finals !== 1) {
    throw new Error(`the playoffs have ${matches} matches, and ${finals} grand finals`);
  }
  console.log(`the playoffs have ${matches} matches`);
}

/** The day on Home, which is its title. */
async function dayOnHome(app: WebdriverIO.Browser): Promise<string> {
  await app.$("h2=Next match").waitForDisplayed({ timeout: 20_000 });
  return app.$("h1").getText();
}

/** Every day is saved, and only the last ones stay beside the first day. */
function checkAutomaticSaves(): void {
  const saves = readdirSync(join(data, "saves")).filter((name) => name.endsWith(".sqlite"));
  if (saves.length !== 4) {
    throw new Error(`expected the first day and three more saves, found: ${saves.join(", ")}`);
  }
  console.log("the first day and the last three days are saved");
}

/** spec: LOOP-001 and spec: MTCH-007. Returns the day of the match. */
async function playFirstMatch(app: WebdriverIO.Browser, team: string): Promise<string> {
  await app.$("nav").$("a*=Home").click();
  const first = await dayOnHome(app);
  await app.$("header").$("button*=Continue").click();
  await app.$("header").$("button*=Play match").waitForDisplayed({ timeout: 20_000 });
  const day = await dayOnHome(app);
  if (day === first) {
    throw new Error(`time didn't move from ${first}`);
  }
  await app.$("header").$("button*=Play match").click();
  await app.$("h2*=What you know about").waitForDisplayed({ timeout: 20_000 });
  await app.$("footer").$("button*=Play").click();
  await app.$("h2=What changed").waitForDisplayed({ timeout: 20_000 });
  const title = await app.$("h1").getText();
  if (!/You (won|lost)/.test(title)) {
    throw new Error(`the match ended with "${title}"`);
  }
  console.log(`${team} played on ${day}: ${title.trim()}`);
  checkAutomaticSaves();
  await app.$("footer").$("button*=Back to Home").click();
  await checkNews(app, team);
  return dayOnHome(app);
}

/** spec: NEWS-011. The match is in the news, in words from the real world. */
async function checkNews(app: WebdriverIO.Browser, team: string): Promise<void> {
  await app.$("nav").$("a*=News").click();
  const article = await app.$("main").$(`article*=${team}`).getElement();
  await article.waitForDisplayed({ timeout: 20_000 });
  const words = (await article.getText()).replace(/\s+/g, " ");
  if (words.includes("{$")) {
    throw new Error(`an article still has a gap: ${words}`);
  }
  console.log(`the news wrote: ${words}`);
  await app.$("nav").$("a*=Home").click();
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

/** spec: SETT-001 and spec: GAME-006 */
async function checkRestart(chosen: string, team: string, day: string): Promise<void> {
  await withGame(async (app) => {
    if ((await theme(app)) !== chosen) {
      throw new Error(`the game forgot the ${chosen} theme`);
    }
    console.log(`the game remembers the ${chosen} theme after a restart`);
    await app.$("button*=Resume").click();
    const today = await dayOnHome(app);
    // Today's match is over, so time moves on.
    await app.$("header").$("button*=Continue").waitForDisplayed();
    if (today !== day) {
      throw new Error(`the career was on ${day}, and is on ${today} after a restart`);
    }
    await checkSquad(app, team);
    console.log(`the career goes on after a restart, on ${today}`);
  });
}

/** spec: GAME-019, and a damaged save in the folder of the real app. */
async function checkLoadGame(team: string): Promise<void> {
  const broken = join(data, "saves", "00000000000000ff-5.sqlite");
  writeFileSync(broken, "Half a save.");
  await withGame(async (app) => {
    await app.$("button*=Load game").click();
    await app.$("h1=Load game").waitForDisplayed({ timeout: 20_000 });

    await app.$("button*=Can't be read").click();
    await app.$("button*=Copy the details").click();
    await app.$("p=Copied.").waitForDisplayed();
    await app.$("button*=Delete").click();
    await app.$("[role=alertdialog]").$("button*=Delete").click();
    await app.$("[role=alertdialog]").waitForExist({ reverse: true });
    if (existsSync(broken)) {
      throw new Error("the damaged save is still there");
    }
    console.log("a damaged save says why, and can be deleted");

    await app.$("button*=Rename").click();
    await app.$("[role=dialog] input").setValue("Before the derby");
    await app.$("[role=dialog]").$("button*=Rename").click();
    await app.$("button*=Before the derby").waitForDisplayed();
    await app.$("footer").$("button*=Load").click();
    await dayOnHome(app);
    await checkSquad(app, team);
    console.log("a renamed save loads");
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
// A failure that nothing waits for ends Node before `finally` runs.
process.once("exit", () => driver.kill());
try {
  await waitForDriver();
  let chosen = "";
  let team = "";
  let day = "";
  await withGame(async (app) => {
    team = await startCareer(app);
    await checkTournaments(app, team);
    day = await playFirstMatch(app, team);
    chosen = await chooseOtherTheme(app);
  });
  await checkRestart(chosen, team, day);
  await checkLoadGame(team);
  await checkQuit();
  checkFolders();
} finally {
  const stopped = once(driver, "exit");
  driver.kill();
  await stopped;
  await removeHome();
}
