# Discord Quest Claimer for Sunbird (Discord Phoenix / Rust)

Language : [🇺🇸 English](README.md) | [🇹🇭 ไทย](README_th.md)

**quest-claim** is `discord-questclaim.js` v6.10 ported to a Rust (WebAssembly) plugin for **[Sunbird](https://github.com/sunbird-tools/sunbird)**, the client mod for **Discord Phoenix** (Discord's new native client, rewritten in Rust).

Phoenix is not Electron, so it has no Developer Console (`Ctrl+Shift+I`) and no webpack to paste the JavaScript into. This plugin works through Sunbird's plugin API instead.

> [!CAUTION]
> Automating quests breaks Discord's Terms of Service, and Discord is actively flagging it (see the [main README](../README.md)). Your account may lose Quest access or face other action. **Use at your own risk**, ideally on an alternative account.

---

## 📦 What's in this folder

| File | What it is |
| --- | --- |
| [`quest-claim.wasm`](quest-claim.wasm) | The built plugin, ready to install in Sunbird |
| [`quest-claim/src/lib.rs`](quest-claim/src/lib.rs) | Rust source |
| [`quest-claim/Cargo.toml`](quest-claim/Cargo.toml) | Crate manifest for Sunbird's `plugins/` workspace |
| [`build-windows.ps1`](build-windows.ps1) | Windows build script (can also install straight into a running Discord) |

---

## 🌟 Features

* **Every quest type the script handled**
  * 📺 `WATCH_VIDEO` / `WATCH_VIDEO_ON_MOBILE`: posts `video-progress` 15 s at a time every 10 s, with random jitter.
  * 🎮 `PLAY_ON_DESKTOP`: sends `/quests/{id}/heartbeat` with the game's `application_id` every 20 s; no game install needed.
  * 🎥 `STREAM_ON_DESKTOP`: heartbeats with a `stream_key` from a DM channel.
  * 🧩 `PLAY_ACTIVITY`: heartbeats with a `stream_key` from your first DM, else a server voice channel.
* **Accept new quests in-app:** a checkbox per quest plus Select All; quests are accepted one at a time with a short gap.
* **Control window:** the current game, progress updating every second, time left and a progress bar, plus **every** quest with its state (⏳ running / ✅ completed, ready to claim / 🎁 claimed / ⌛ expired).
* **Stall guard:** if the server counts nothing (stuck at 0 for more than 4 heartbeats, about 1.5 min) or no Application ID can be found, the quest is skipped and retried after 5 minutes.
* **Real activity only mode:** sends no heartbeats; follows the progress from a game or stream you really run (replaces the script's Vesktop mode).
* **Diagnostics:** logs the client, account and quest state and copies it to the clipboard (replaces `nam.debugVesktop()`).
* **Notifications** when a quest finishes and when all are done.

---

## 🛠️ Requirements

1. **Discord Phoenix:** currently in early access for Nitro members under **Settings → Phoenix**.
2. **Sunbird:** install from [sunbird.tools](https://sunbird.tools/) or [Sunbird's GitHub](https://github.com/sunbird-tools/sunbird) (Windows, macOS, Linux, Android, iOS). Always open Discord **through Sunbird** so plugins load.

> Tested on **Windows (Desktop Phoenix)**. Mobile should mostly work through the same API, but it is untested.

---

## 📥 Installation

### Option 1: install from file (recommended)

1. Download [`quest-claim.wasm`](https://github.com/Nattapat2871/discord-questclaim/raw/main/sunbird-phoenix/quest-claim.wasm).
2. Open Discord through **Sunbird**.
3. Go to **Settings (⚙️) → Sunbird**.
4. Choose **Install from file** and pick `quest-claim.wasm`.
5. Turn on **quest-claim** (it ships **off**). Sunbird shows the ToS warning; accept it.

### Option 2: drop it in the plugins folder (Windows)

1. Quit Discord.
2. Copy `quest-claim.wasm` to:
   ```
   %LOCALAPPDATA%\Discord\phoenix\sunbird\plugins\
   ```
3. Open Discord through Sunbird and turn the plugin on in **Settings → Sunbird**.

### Updating

Install the new file the same way. If an icon doesn't appear, restart Discord once.

---

## 🚀 How to use

### 1. Accept quests

Either:
* accept them yourself in **Discover → Quests**, or
* open the Quest Claim window (step 2), tick the quests you haven't accepted (or **Select All Quests**) and press **Accept Selected**.

### 2. Open the control window

| Where | What it looks like |
| --- | --- |
| **Server rail** (left, under other plugins such as Read All) | **Quest Claim** button |
| **Account row** (bottom left), beside Mute | List icon (may need one Discord restart the first time) |
| **Channel header**, beside the member list button | List icon (channels with a member list only) |
| **Shortcut** | `Ctrl + Shift + Q` |
| **Settings → Sunbird → quest-claim** | **Open quest list** button |

> Sunbird has no plugin slot in the window title bar (beside the inbox) and no free-floating overlay, so the old bottom-right card became this window.

### 3. The Discord-QuestClaim window

```
┌───────────────────────────────────────────────────────┐
│ Discord-QuestClaim                                  ✕ │
│ By Nattapat2871 · Ctrl+Shift+Q                        │
│                                                       │
│ Doing Quest: ARK: Survival Ascended                   │  ← current quest/game
│ Progress: 648/900s (Left: 04:12)                      │  ← updates every second
│ ███████████████████████████░░░░░░░░░                  │
│ Quests (69 total, 0 not accepted)                     │
│ [🎮] ARK / ARK: Survival Ascended  ⏳ 618/900s        │
│ [📺] Discord / Crossfire           ⏳ 0/121s          │
│ [🎮] Marvel Rivals / S11.5 Play    ✅ Completed...    │
│ [📺] Discord / MONOPOLY GO!        🎁 Claimed         │
│ ...                                                   │
│ [ Stop ] [ Refresh ] [ Diagnostics ] [ GitHub ] [Close]│  ← always visible
└───────────────────────────────────────────────────────┘
```

| Button | What it does |
| --- | --- |
| **Start / Stop** | Starts or stops working through quests (replaces `nam.close()`). Start resumes from the progress the server saved. |
| **Accept Selected** | Accepts the ticked quests (shown only while some are unaccepted). |
| **Refresh** | Reloads the quest list. The list's numbers refresh here; the status at the top updates on its own every second. |
| **Diagnostics** | Writes debug info to the log and copies it to the clipboard. |
| **GitHub** | Opens this repo. |
| **Close** | Closes the window; quests keep running in the background. |

### 4. Wait, then claim the rewards yourself

Quests run one at a time, like the script. A game quest takes about 15 minutes (900 s); video quests wait their turn behind it.

When everything is done you get an "All quests finished!" notification and the plugin stops after 15 seconds. Then go to **Discover → Quests** and **claim your rewards manually**; the plugin does not claim them.

---

## ⚙️ Settings (Settings → Sunbird → quest-claim)

| Setting | Default | Description |
| --- | --- | --- |
| **Start** | button | Starts working through quests |
| **Stop** | button | Stops |
| **Open quest list** | button | Opens the control window |
| **Diagnostics** | button | Same as the window's button |
| **Start on launch** | on | Starts automatically when Discord opens |
| **Real activity only** | off | Play and stream quests send no heartbeats and wait for progress from a game or stream you really run (turn on Activity Privacy → Share your detected activities). After about 2 minutes with no progress it moves on. |
| **Notify** | on | Notification when a quest finishes |
| **Status panel** | off | Also shows status above the account row (some Discord builds draw it without a background, so it's off by default) |

---

## 🔁 Compared with the JS script

| `discord-questclaim.js` | Sunbird plugin |
| --- | --- |
| Pasted into the `Ctrl+Shift+I` console | Installed once, loads with Discord |
| Floating card, bottom right | Discord-QuestClaim window and a server-rail button |
| `nam.close()` | **Stop** button |
| `nam.debugVesktop()` | **Diagnostics** button |
| Patches `RunningGameStore` / `ApplicationStreamingStore` so Discord sends heartbeats | Sends `/quests/{id}/heartbeat` itself; Phoenix has no webpack stores |
| Vesktop real-activity mode | **Real activity only** switch |
| "Ding" sound | System notification (Phoenix has no Web Audio) |
| Retries a failed quest immediately | Rests a failed quest for 5 minutes first |

---

## 🧑‍💻 Building from source

The plugin is a Rust crate built for `wasm32-unknown-unknown` against Sunbird's SDK (`sunbird-sdk`) and wrapped as a WebAssembly component by Sunbird's `plugin-pack`.

### Requirements

* [Rust (rustup)](https://rustup.rs/); the pinned toolchain (`nightly-2026-11-20`) installs itself from Sunbird's `rust-toolchain.toml`
* [Git](https://git-scm.com/)
* `wasm-opt` from [binaryen](https://github.com/WebAssembly/binaryen/releases)

### Linux / macOS

```bash
git clone --depth 1 https://github.com/sunbird-tools/sunbird.git
git clone https://github.com/Nattapat2871/discord-questclaim.git
cp -r discord-questclaim/sunbird-phoenix/quest-claim sunbird/plugins/quest-claim
cd sunbird
# add "quest-claim" to the members list in plugins/Cargo.toml (GNU sed shown)
sed -i 's/^  "questify",/  "quest-claim",\n  "questify",/' plugins/Cargo.toml
cargo run --release -p plugin-pack -- plugins/quest-claim --out out
# result: out/quest-claim.wasm
```

### Windows

Use [`build-windows.ps1`](build-windows.ps1) in PowerShell:

```powershell
# build only: %USERPROFILE%\sunbird-build\out\quest-claim.wasm
.\build-windows.ps1

# build and install into a Discord already running through Sunbird (no restart)
.\build-windows.ps1 -Install
```

It clones Sunbird, copies the source, adds it to the workspace, installs the GNU toolchain, downloads `wasm-opt` and builds. With `-Install` it sends the file to Discord through Sunbird's debug shell (`127.0.0.1:4242`).

> **Why the GNU toolchain:** the MSVC toolchain needs `link.exe` from Visual Studio Build Tools, while the GNU one ships its own linker. The script also takes any MinGW/WinLibs `gcc` off PATH for the build, since a broken one (e.g. missing `collect2.exe`) makes the build fail.

---

## ❓ FAQ / troubleshooting

**Q: I can't see the Quest Claim button.**
A: Check that quest-claim is on in **Settings → Sunbird** and that Discord was opened through Sunbird. The account-row icon may need one restart; the channel-header icon only shows in channels with a member list.

**Q: Ctrl+Shift+Q does nothing.**
A: Click into the Discord window first and try again, or use the Quest Claim button.

**Q: A game quest stays at 0 and says the server rejected it.**
A: The server isn't counting heartbeats for that quest. It's rested for 5 minutes and retried; if it still fails, turn on **Real activity only** and run the real game.

**Q: Video quests never start.**
A: Quests run one at a time; videos wait for the game quests ahead of them (about 15 minutes each).

**Q: The quest finished but I got no reward.**
A: The plugin only completes quests. Claim the reward yourself in **Discover → Quests**.

**Q: Where are the logs?**
A: Open Sunbird's DevTools with `Ctrl+Shift+X` (`Cmd+Shift+X` on macOS); the plugin's lines start with `[Discord-QuestClaim]`. Or press **Diagnostics** to copy everything to the clipboard.

**Q: Can I get banned?**
A: There is real risk. The plugin sends heartbeats straight to Discord's servers, and Discord is detecting quest automation. Use at your own risk.

---

**Developed by [Nattapat2871](https://github.com/Nattapat2871)** · This plugin lives in this repo and is not an official Sunbird plugin.
