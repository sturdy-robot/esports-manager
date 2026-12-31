<!--
SPDX-FileCopyrightText: 2026 Pedrenrique G. Guimarães <admin@esportsmanager.net>

SPDX-License-Identifier: GPL-3.0-or-later
-->

# 0011. Start on NVIDIA cards under Linux

- **Status:** Proposed
- **Date:** 2026-12-31

## Context

On Linux, Tauri draws the window with WebKitGTK. With NVIDIA's own driver, two things go wrong before the user sees anything:

- **On Wayland**, the program can close at once with `Error 71 (Protocol error) dispatching to Wayland display`. Openfoot Manager did this with WebKitGTK 2.52.5. [WebKit bug 280210](https://bugs.webkit.org/show_bug.cgi?id=280210) has reports up to 2.54.1.
- **On X11**, the window can stay blank with `Failed to create GBM buffer`, while the program keeps running.

Openfoot Manager first turned off WebKitGTK's fast path, called DMABUF, on every Linux computer. The crash went away, but animations took 224 ms a frame instead of 17 ms.

We measured a full-window animation on 2026-12-31, on a laptop with an Intel HD 630 and a GTX 1060, driver 580.196.07, WebKitGTK 2.54.3 and KDE:

| Setting | Wayland | X11 |
|---|---|---|
| none | 17 ms | blank |
| `__NV_DISABLE_EXPLICIT_SYNC=1` | 17 ms | blank |
| `WEBKIT_DISABLE_DMABUF_RENDERER=1` | 28 ms on the real desktop, 17 ms on a virtual one | 17 ms |
| `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` | 17 ms on a virtual desktop | 17 ms |

Limits of these numbers: they come from one computer. The other Wayland rows had one run on the real desktop and one on a virtual one. X11 means XWayland, not a real X11 session.

Wayland now works here with no setting. We don't know if WebKitGTK, the driver or another library fixed it. [A WebKit fix](https://github.com/WebKit/WebKit/pull/75772) was merged on 2026-10-05, but no release notes mention it.

## Decision

- **When NVIDIA's own driver is loaded, the game sets one variable before the window opens:**
  - on Wayland, `__NV_DISABLE_EXPLICIT_SYNC=1`, which keeps the fast path
  - on X11, `WEBKIT_DISABLE_DMABUF_RENDERER=1`
- **Other computers get no variable.**
- **The user can decide** with `ESM_GRAPHICS`: `auto` is the default, `safe` turns the fast path off, and `off` sets nothing. Any other value stops the game with a message.
- **The game never changes a choice the user made.** If one of WebKitGTK's or NVIDIA's variables for this is already set, the game sets nothing.
- **The game starts itself again with the variable set, once at most.** Changing the environment of a running program is unsafe code, which this project forbids.
- **Screens must not use `backdrop-filter` or view transitions.** With the fast path off, the first [doesn't draw](https://bugs.webkit.org/show_bug.cgi?id=303811) and the second [can crash](https://bugs.webkit.org/show_bug.cgi?id=324730).

## Alternatives

- **Turn the fast path off for everyone.** It made Openfoot Manager slow, even on computers without the problem.
- **Set nothing on WebKitGTK versions with the fix.** We can't tell which versions have it, and the setting costs nothing we could measure.
- **Count failed starts and switch to the safe path by itself**, as Openfoot Manager does. It misses a blank window, because the program keeps running. It also needs a file written before the data folder of [ADR 0009](0009-portable-data-folder.md) is known.
- **The `webkit2gtk-nvidia-quirk` crate.** It covers more desktops, but our rule is short and has no dependency.

## Consequences

- A user with a blank window can't reach Help or Settings, so the README has the instructions.
- AppImages carry their own WebKitGTK, which can be older than the system's. They must be tested on an NVIDIA computer before a release.
- Openfoot Manager's AppImages also failed on new systems because they carried an old `libwayland-client`. Tauri's CLI fixed that in 2.12.1, and we use 2.13.1. The release build must check that the file isn't inside.
- Measure again when a new WebKitGTK or NVIDIA driver causes reports.

## Enforcement

- Tests in `src-tauri/src/linux_graphics.rs` cover every rule above, and start a real process again.
- `quality.toml` bans the two effects in `src/`.
- CI has no NVIDIA card, so only a person can check that the window draws on one.
