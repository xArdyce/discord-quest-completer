# Discord Quest Completer

A Windows desktop app built with **Tauri v2**, **Vue 3**, **TypeScript**, and **Rust** (`eframe`/`egui` companion runner) for testing Discord RPC presence and launching a lightweight dummy runner process (`dummy-runner.exe`) for detectable Discord applications.

---

## For Friends: How to Use the Release

1. **Download the release archive**
   * Go to the [Releases](https://github.com/xArdyce/discord-quest-completer/releases) page and download **`discord-quest-completer-windows-x64.zip`**.
2. **Extract the entire folder first**
   * Right-click the `.zip` file and choose **Extract All...** (do **not** run the `.exe` directly from inside the zip view).
   * Keep **`resources\dummy-runner.exe`** in the same folder next to **`discord-quest-completer.exe`**.
3. **Run the app**
   * Open `discord-quest-completer.exe`.
   * If Windows SmartScreen warns about an unrecognized/unsigned local app, click **More info** -> **Run anyway**.

### Operating the App
1. **Load & search games:** The app fetches Discord's detectable applications list so you can search by game name, executable name, alias, or 64-bit application ID.
2. **Select a game & executable:** Pick an entry from the list and check or adjust the target executable name (for example `game.exe`). Optionally enter a relative subfolder path.
3. **Create the runner copy (`1. Create Fake Game`):** Copies the bundled `dummy-runner.exe` into your local app data folder under `games\<app_id>\` using your chosen executable name.
4. **Start / stop the process (`2. Start Process` / `Stop Process`):**
   * Toggle **Start runner window hidden (`--tray`)** if you want the dummy runner window hidden/minimized to tray on launch.
   * Click **2. Start Process** to launch the runner executable so Discord's process detector can pick it up.
   * Click **Stop Process** when done to terminate that executable name.
5. **Connect / disconnect Discord RPC (optional):**
   * Fill in optional activity fields (**Details**, **State**, **Large Image Key**, **Large Image Text**, and activity kind) and click **Connect RPC** to broadcast Rich Presence via Discord RPC, or **Disconnect RPC** to clear and disconnect.
6. **Check the activity log:** Watch the log panel at the bottom for status updates, RPC connection info, or error messages.

---

## Development & Release Commands

### Run in Development Mode
Make sure `src-tauri\resources\dummy-runner.exe` exists first (or build it), then start Vite + Tauri:

```powershell
cargo build --release --manifest-path dummy-runner\Cargo.toml
New-Item -ItemType Directory -Force -Path "src-tauri\resources" | Out-Null
Copy-Item "dummy-runner\target\release\dummy-runner.exe" "src-tauri\resources\dummy-runner.exe" -Force

pnpm tauri dev
