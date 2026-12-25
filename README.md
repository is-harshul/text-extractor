# Text Extractor

A cross-platform Tauri desktop utility that extracts text from any region of your screen — including text inside images, videos, and other non-copyable interfaces — using on-device OCR (Apple Vision on macOS, Tesseract on Windows/Linux).

Press the global hotkey, drag a rectangle, and the recognised text lands on your clipboard.

**Website:** [harshulkansal.in/apps/text-extractor](https://harshulkansal.in/apps/text-extractor)

> Status: Tauri 2.x · macOS / Linux / Windows · 100% local OCR (no cloud calls)

### Demo

https://github.com/user-attachments/assets/8a52013b-8141-4103-b866-d448baca3db9

---

## Features

- **Copy the uncopyable** — text in videos, images, screenshots, PDFs and apps that block selection. The screen is captured the moment you press the hotkey, so you select from a still frame.
- **Plain text, Markdown or HTML** — pick a format in the overlay's pill. Markdown/HTML turn headings and bullet/numbered lines into real headings and lists; HTML is copied as rich text with a plain-text fallback. Your choice is remembered.
- **Multiple displays** — the overlay opens on the display under your pointer (mixed Retina + non-Retina setups included), and on top of native full-screen apps.
- **Menu bar app** — no window, no Dock icon. Left-click the tray icon to capture; right-click for Screen Recording status, Launch at Login and Quit.
- **Private** — OCR runs on-device. No account, no telemetry, no network calls; the screenshot is discarded once the text is copied.

---

## Table of contents

- [Features](#features)
- [How it works](#how-it-works)
- [Quick start (users) | Download](#quick-start-users)
- [Quick start (developers)](#quick-start-developers)
- [Building distributable installers](#building-distributable-installers)
- [Platform notes](#platform-notes)
- [Project layout](#project-layout)
- [Architecture notes](#architecture-notes)
- [Roadmap](#roadmap)

---

## How it works

1. App runs in the system tray (no main window).
2. Global hotkey `Ctrl+Shift+T` (Windows/Linux) / `Cmd+Shift+T` (macOS) triggers a screen capture.
3. A transparent fullscreen overlay opens for selection.
4. The selected region is cropped and run through OCR: Apple's Vision framework on macOS (accurate mode + language correction), Tesseract on Windows/Linux (after upscaling + grayscaling).
5. Result is written to the clipboard (plain text, Markdown or HTML) with a notification toast.

---

## Quick start (users)

> Just want to use the app? Grab the installer for your OS, install, launch — done.

### Download

Latest installers: [**Releases page**](https://github.com/is-harshul/text-extractor/releases/latest) · current **v0.2.3**.

| OS | Installer | Direct download |
| --- | --- | --- |
| macOS (Apple silicon — M1/M2/M3) | `Text Extractor_0.2.3_aarch64.dmg` | [⬇ download](https://github.com/is-harshul/text-extractor/releases/latest/download/Text.Extractor_0.2.3_aarch64.dmg) |
| macOS (Intel) | `Text Extractor_0.2.3_x64.dmg` | [⬇ download](https://github.com/is-harshul/text-extractor/releases/latest/download/Text.Extractor_0.2.3_x64.dmg) |
| Windows (installer) | `Text Extractor_0.2.3_x64-setup.exe` | [⬇ download](https://github.com/is-harshul/text-extractor/releases/latest/download/Text.Extractor_0.2.3_x64-setup.exe) |
| Windows (MSI) | `Text Extractor_0.2.3_x64_en-US.msi` | [⬇ download](https://github.com/is-harshul/text-extractor/releases/latest/download/Text.Extractor_0.2.3_x64_en-US.msi) |
| Linux (.deb) | `Text Extractor_0.2.3_amd64.deb` | [⬇ download](https://github.com/is-harshul/text-extractor/releases/latest/download/Text.Extractor_0.2.3_amd64.deb) |
| Linux (.AppImage) | `Text Extractor_0.2.3_amd64.AppImage` | [⬇ download](https://github.com/is-harshul/text-extractor/releases/latest/download/Text.Extractor_0.2.3_amd64.AppImage) |

> Direct-download links hit GitHub's `/releases/latest/download/<filename>` redirect — auto-tracks the newest release. GitHub stores asset filenames with `.` in place of spaces, so the URL has `Text.Extractor_...` while the file you save is named `Text Extractor_...`.
>
> If a link 404s after a version bump, the version segment in the filename changed (e.g. `0.1.0` → `0.2.3`). Open the [Releases page](https://github.com/is-harshul/text-extractor/releases/latest) and grab the file by hand.


### macOS

1. Download the DMG for your Mac from the table above: `aarch64` for Apple silicon, `x64` for Intel. Requires macOS 11 Big Sur or newer.
2. Open the DMG, drag **Text Extractor** to Applications.
3. **First launch:** right-click the app → **Open** → **Open**. (The app is unsigned; this bypasses Gatekeeper one time.)
   Alternative one-liner:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Text Extractor.app"
   ```
4. Grant **Screen Recording** permission when macOS asks (System Settings → Privacy & Security → Screen Recording), then reopen the app. Without this, captures are black.
5. Press **`Cmd+Shift+T`** anywhere → drag a rectangle → text is on your clipboard.

### Linux

1. Install the `.deb` (Debian/Ubuntu): `sudo dpkg -i text-extractor_<version>_amd64.deb`
   Or run the `.AppImage`: `chmod +x Text\ Extractor_*.AppImage && ./Text\ Extractor_*.AppImage`
2. Press **`Ctrl+Shift+T`** → drag → paste.

### Windows

1. Run the `.msi` or `.exe` installer.
2. Press **`Ctrl+Shift+T`** → drag → paste.

---

## Quick start (developers)

### Prerequisites

- [Rust](https://rustup.rs/) (1.77+)
- [Node.js](https://nodejs.org/) (18+)
- Platform-specific Tauri prerequisites: <https://v2.tauri.app/start/prerequisites/>

### macOS: Xcode

On macOS, OCR uses Apple's Vision framework through a small Swift file ([src-tauri/src-swift/vision_ocr.swift](src-tauri/src-swift/vision_ocr.swift)) that [build.rs](src-tauri/build.rs) compiles with `swiftc` for the target architecture. Install Xcode (or the Command Line Tools). Tesseract is **not** needed on macOS.

### Windows/Linux: Tesseract (system dependency)

The Rust `tesseract` crate links to libtesseract (a non-macOS dependency only).

| Platform | Install |
| --- | --- |
| **Debian/Ubuntu** | `sudo apt install libtesseract-dev libleptonica-dev clang` |
| **Fedora** | `sudo dnf install tesseract-devel leptonica-devel clang` |
| **Arch** | `sudo pacman -S tesseract leptonica clang` |
| **Windows** | Install [UB Mannheim Tesseract](https://github.com/UB-Mannheim/tesseract/wiki), add to `PATH`. May need `TESSDATA_PREFIX` pointing at the `tessdata` directory. |

> When shipping to end users, **vendor** the Tesseract binaries inside your installer rather than asking users to install them.

### Setup

```bash
npm install
```

If `src-tauri/icons/` is empty, generate icons from a 1024×1024 PNG:

```bash
npm run tauri icon path/to/source.png
```

### Dev mode

```bash
npm run tauri dev
```

App launches into the system tray. Press the hotkey to trigger capture.

---

## Building distributable installers

A helper script wraps `tauri build` and collects every installer into `release/` so you can zip and send to friends.

### One-liners

```bash
npm run dist           # macOS: universal DMG (arm64 + Intel) — slowest, widest reach
npm run dist:host      # current arch only — fastest, recommended for testing
npm run dist:arm64     # Apple silicon only
npm run dist:x86_64    # Intel only
```

On Linux the script auto-builds `.deb` + `.AppImage`. On Windows it auto-builds `.msi` + `.exe` (NSIS).

### What you get

```
release/
└── Text Extractor_0.2.3_universal.dmg     # macOS
    Text Extractor_0.2.3_amd64.deb         # Linux
    text-extractor_0.2.3_amd64.AppImage    # Linux
    Text Extractor_0.2.3_x64_en-US.msi     # Windows
    Text Extractor_0.2.3_x64-setup.exe     # Windows
```

Send the file → friend installs → done.

### What the script does

[scripts/build-installer.sh](scripts/build-installer.sh):

1. Verifies `node`, `npm`, `cargo` are installed.
2. Runs `npm install` if `node_modules/` is missing.
3. On macOS, `rustup target add`s required arches automatically.
4. Calls `npx tauri build` with the right `--bundles` for the host OS.
5. Copies every produced installer into `release/`.

### Manual build (no script)

```bash
npm run tauri build
```

Bundles land in `src-tauri/target/release/bundle/`.

### Publishing to GitHub Releases

Two paths — pick whichever fits.

#### A. Local build, then publish (fast, single OS)

Build on your machine, attach DMG/installer to a GitHub Release in one shot:

```bash
# bumps no version — uses current package.json version as tag
npm run dist:publish
```

What it does:
1. Runs the normal `npm run dist` build (universal macOS DMG by default).
2. Reads `version` from [package.json](package.json), tags `v<version>`, pushes tag.
3. `gh release create` (or `gh release upload --clobber` if tag already exists) attaches everything in `release/`.

Override target arch:

```bash
PUBLISH=1 bash scripts/build-installer.sh host    # current arch only
PUBLISH=1 bash scripts/build-installer.sh arm64
```

Requires: `gh auth login` once.

#### B. CI builds for all OSes on tag push (recommended)

[.github/workflows/release.yml](.github/workflows/release.yml) builds **macOS arm64 + macOS Intel + Linux (.deb/.AppImage) + Windows (.msi/.exe)** in parallel, then publishes a single GitHub Release with all artifacts attached.

Release with one command (clean tree on `main` required):

```bash
npm run deploy -- patch   # or minor / major
```

[scripts/deploy.js](scripts/deploy.js) bumps the version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and this README, commits, tags `vX.Y.Z` and pushes `main` + the tag — which triggers the workflow.

Both macOS jobs run on the `macos-15` (Apple silicon) runner; the Intel build is cross-compiled there. (GitHub retired the `macos-13`/`macos-14` images.)

Or manually from the **Actions** tab → **Release** → **Run workflow** → enter tag.

Friends download from `https://github.com/is-harshul/text-extractor/releases/latest`.

> First run takes ~15–25 min (cold Rust builds on 4 OSes, plus Tesseract on Windows/Linux). Subsequent runs cache and finish in ~5–10 min.
>
> Windows job uses `vcpkg` for Tesseract. If the build fails on Windows, the most common fix is regenerating `vcpkg` cache — see [tauri-apps/tauri#windows-tesseract](https://v2.tauri.app/distribute/windows-installer/) docs.

### Code signing (optional, recommended for wider distribution)

Without signing, friends will hit OS warnings ("unidentified developer" / SmartScreen). To skip the warnings:

- **macOS:** Apple Developer ID ($99/yr). Configure `bundle.macOS.signingIdentity` in [src-tauri/tauri.conf.json](src-tauri/tauri.conf.json) and set `APPLE_ID` / `APPLE_PASSWORD` for notarization.
- **Windows:** EV or OV code-signing certificate. Configure `bundle.windows.certificateThumbprint`.
- **Linux:** no signing required, but consider hosting the `.deb` in a PPA / providing a `.repo`.

See <https://v2.tauri.app/distribute/> for full guides.

---

## Platform notes

### macOS
- First launch requires **Screen Recording** permission (System Settings → Privacy & Security → Screen Recording). Without it `xcap` returns a black image.
- Unsigned builds trigger Gatekeeper. Right-click → Open works, or strip quarantine: `xattr -dr com.apple.quarantine "/Applications/Text Extractor.app"`.

### Linux
- **X11:** works out of the box.
- **Wayland:** `xcap` uses the `xdg-desktop-portal` protocol, which prompts the user to grant screen access *every capture session*. Wayland design decision — no way around it. Recommend X11 to users for a smoother experience.

### Windows
- Smoothest of the three. Make sure your installer bundles `tesseract.dll`, `leptonica.dll`, and the `tessdata` folder (English language data ≈ 15 MB).

---

## Project layout

```
text-extractor/
├── src/                       # React overlay UI
│   ├── App.tsx                # Selection rectangle, masks, hint UI
│   ├── main.tsx               # React entry
│   └── styles.css             # Overlay styles
├── src-tauri/
│   ├── src/
│   │   ├── main.rs            # Desktop entry point
│   │   ├── lib.rs             # Tauri setup, tray, hotkey, commands
│   │   ├── capture.rs         # xcap-based capture of the monitor under the cursor
│   │   ├── ocr.rs             # OCR: Vision (macOS) / Tesseract (Windows, Linux)
│   │   └── format.rs          # Plain → Markdown / HTML conversion
│   ├── src-swift/
│   │   └── vision_ocr.swift   # Apple Vision OCR, called from Rust via FFI
│   ├── capabilities/
│   │   └── default.json       # Tauri 2 permissions
│   ├── Cargo.toml
│   └── tauri.conf.json
├── scripts/
│   ├── build-installer.sh     # Distributable-installer builder
│   └── deploy.js              # Version bump + tag + push (triggers CI release)
├── index.html
├── package.json
├── tsconfig.json
└── vite.config.ts
```

---

## Architecture notes

- **Capture is taken before the overlay shows** so the user selects against a frozen, pre-captured image. Capturing *after* selection causes flicker and includes the overlay in the screenshot.
- **OCR runs on a blocking task** (`tokio::task::spawn_blocking`) so it doesn't stall the Tauri event loop.
- **The overlay window is hidden, not closed**, between captures. Recreating windows is slow on macOS and would add noticeable latency.
- **Scale factors are computed in the renderer** (`physicalWidth / window.innerWidth`, at selection time) to handle HiDPI/Retina displays.
- **Multi-monitor: the monitor under the cursor is captured, and the overlay is placed on exactly that monitor.** On macOS the cursor is read via CoreGraphics in global logical points (tao's `cursor_position()` scales by the *primary* display's factor, which matched no monitor on Retina-laptop + external setups), and the overlay frame is set directly on the `NSWindow` on the main thread, after simple fullscreen, so mixed-DPI setups line up.

---

## Roadmap

- Language picker (OCR is English-only today; Vision and Tesseract both support many more)
- Selection refinement before commit (drag handles to adjust the rectangle)
- Optional cloud OCR (Google Vision) for higher accuracy
- Capture history (last N extractions, accessible from tray)
- Settings window (custom hotkey, OCR language, preprocessing toggles)

---

## License

MIT — see [LICENSE](LICENSE).
