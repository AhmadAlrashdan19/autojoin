# autojoin

![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)

Automatically join your recurring Microsoft Teams meetings in a real browser, stay for as long as you configure, then leave. If the join fails, a loud alarm tells you to join manually.

Written in Rust. Drives Chromium-based browsers through the Chrome DevTools Protocol ([chromiumoxide](https://github.com/mattsse/chromiumoxide)).

<!-- Add a short GIF or screenshot of a successful run here -->

## Why

I have an online class every Monday and Wednesday. Joining on time, every time, is easy to forget. autojoin does it for me and wakes me up if something goes wrong.

## Features

- Joins a Teams meeting from its link, clearing the usual popups ("Continue on this browser", "Continue without audio or video").
- Multiple meetings in one config. The right one is picked by weekday and time (within 20 minutes of now), or by name with `--meeting <name>`.
- Persistent browser profile, so you sign in once and the session survives restarts.
- Retries with backoff, and a screenshot saved on every failed attempt.
- Alarm fallback on failure (Linux: `notify-send` + `paplay`). If you join by hand, the alarm stops and the browser stays open for the stay time.
- Microphone and camera permissions are denied, so you never join with them on.
- Works with Brave, Chrome, Chromium, Edge, Vivaldi, Helium, or any Chromium binary path.
- Workspace layout: shared `core` library, `cli` binary, and an experimental `gui` binary (egui).

## Requirements

- Rust (edition 2024) and Cargo
- A Chromium-based browser
- Linux for the alarm feature (other systems print a message instead)

## Install

```bash
git clone https://github.com/AhmadAlrashdan19/autojoin.git
cd autojoin
cargo build --release -p autojoin-cli
cp target/release/autojoin ~/.local/bin/
```

## Configure

On first run, autojoin creates a config file from `config.example.toml`:

```
~/.config/autojoin/config.toml
```

Set `AUTOJOIN_CONFIG` to use another path.

```toml
[configurations]
home_url = "https://teams.cloud.microsoft/"
email = "you@example.com"      # used for guest sign-in
browser = "brave"              # brave | helium | chrome | chromium | edge | vivaldi | /full/path
stay_minutes = 90              # default stay (optional)

[[meetings]]
name = "math"                                    # unique, case-insensitive
link = "https://teams.cloud.microsoft/..."       # put the link of the Teams room itself, you can find it usually in Teams calendar
days = ["Mon", "Wed"]                            # Mon Tue Wed Thu Fri Sat Sun
time = "17:20"                                   # HH:MM, 24h, local time
# stay_minutes = 90                              # optional per-meeting override
```

## Usage

First, sign in once. A browser window opens; finish login (including MFA), then press Enter in the terminal:

```bash
autojoin --login
```

Then run it:

```bash
autojoin                          # picks the meeting scheduled near now
autojoin --meeting math           # pick by name
autojoin --browser chrome         # override the browser for this run
autojoin --set-as-default --browser chrome   # save the browser in config.toml
```

## Run automatically with systemd (For Linux)

Create `~/.config/systemd/user/autojoin.service`:

```ini
[Unit]
Description=Auto-join Teams meeting

[Service]
Type=oneshot
ExecStart=%h/.local/bin/autojoin
```

Create `~/.config/systemd/user/autojoin.timer`:

```ini
[Unit]
Description=Run autojoin before class

[Timer]
OnCalendar=Mon,Wed 17:20
Persistent=false

[Install]
WantedBy=timers.target
```

Enable it:

```bash
systemctl --user daemon-reload
systemctl --user enable --now autojoin.timer
```

Adjust `OnCalendar` to start a few minutes before your meeting time.

## How it works

1. Launches the browser with a persistent profile.
2. Warms up the signed-in Teams session.
3. Opens the meeting link and keeps clicking through popups until "Join now" is enabled.
4. Counts the join as successful only when a "Leave" or "Hang up" button appears.
5. Stays for the configured time, then closes the browser.
6. On failure: saves a screenshot, rings the alarm, and waits up to 10 minutes for you to join by hand.

## Project layout

```
crates/core   shared library (config, browser automation, events, alarm)
crates/cli    the `autojoin` command-line tool
crates/gui    experimental egui interface
```

## Known limitations

- This tool currently is supporting Linux only, supporting other operating system is coming soon.
- The tool depends on Teams web UI text, so a Teams update can break button matching.
- The GUI is experimental, so using CLI edition is the recommended choice.
- The alarm and notification are implemented for Linux only.

## License

This project is licensed under the [MIT License](LICENSE).
