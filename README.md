# Crate Launcher (Tauri v2 Windows `.exe`)

## Features Included
- **Native Windows File Picker** (`Browse .exe...`) via `tauri-plugin-dialog`
- **HTTP `.zip` Game Downloader & Extractor** via `reqwest` + `zip`
- **Process Spawner** (`launch_game`) with working-directory resolution and CLI arguments
- **GitHub Actions Workflow** (`.github/workflows/build-exe.yml`) that compiles both a portable `.exe` and NSIS setup `.exe`

## How to Get Your `.exe`
1. Push all files in this archive to a GitHub repository (`main` branch).
2. Open the **Actions** tab on GitHub and open the **Build Windows EXE** workflow run.
3. Download **`Crate-Launcher-Windows.zip`** from the **Artifacts** section.
