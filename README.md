<!--
SPDX-FileCopyrightText: 2025 Pedrenrique G. Guimarães <admin@esportsmanager.net>
SPDX-License-Identifier: GPL-3.0-or-later
License-Filename: LICENSES/GPL-3.0-or-later
-->

<div align="center">

![eSports Manager Logo](docs/img/logo.svg)

# eSports Manager

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Last commit](https://img.shields.io/github/last-commit/esports-manager/esports-manager)](https://github.com/esports-manager/esports-manager/commits/develop)
[![GitHub contributors](https://img.shields.io/github/contributors/esports-manager/esports-manager.svg)](https://GitHub.com/esports-manager/esports-manager/graphs/contributors/)

**A free and open source esports management game**

⚠️ **Development status:** the project is starting again from scratch. Nothing is playable yet. ⚠️

</div>

---

**eSports Manager** is a single-player management game in the tradition of Football Manager and [Openfoot Manager](https://github.com/openfootmanager/openfootmanager), set in competitive gaming. You run a professional team: plan scrims and practice, manage each player's schedule, find talent in solo queue, hire players and staff, talk to your players, and prepare the draft.

The game is planned around three genres, a MOBA, an FPS and an RTS, all of them moddable. It is being built with Rust, Tauri, React and Tailwind, and designed to be accessible and translatable from the first screen.

## Blank window or crash on Linux

The game sets itself up for NVIDIA cards. If the window still stays blank or closes at once, start the game from a terminal with the safe setting:

```bash
ESM_GRAPHICS=safe ./esports-manager
```

Then tell us in an issue which graphics card, driver version and desktop you use. `ESM_GRAPHICS=off` makes the game change nothing, and [ADR 0011](docs/adr/0011-linux-graphics.md) explains why this is needed.

## Earlier versions

- [`backup/rust-rewrite-2026-10`](https://github.com/sturdy-robot/esports-manager/tree/backup/rust-rewrite-2026-10): the October 2026 Rust rewrite.
- [`python-final`](https://github.com/sturdy-robot/esports-manager/tree/python-final): the Python implementation.

They are kept for reference only.

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md), and see [docs/](docs/README.md) for the architecture decisions and specs. The design is still being worked out, so open an issue or a discussion before you start on code. We follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Contact

- **Email:** admin@esportsmanager.net
- **[Discussions](https://github.com/esports-manager/esports-manager/discussions)**
- **[GitHub Issues](https://github.com/esports-manager/esports-manager/issues)**, for bug reports and feature requests

## License

eSports Manager is licensed under the GNU General Public License, version 3 or later. This covers both the code and the base-game content.

```
eSports Manager - A free and open source eSports management game
Copyright (C) 2020-2026  Pedrenrique G. Guimarães

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program. If not, see <https://www.gnu.org/licenses/>.
```

For the full license text, see [LICENSE.md](LICENSE.md).
