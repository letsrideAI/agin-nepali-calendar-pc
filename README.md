# Agin Nepali Calendar — Windows `.exe` Cloud Builder

This repository automatically compiles a lightweight (~3-5 MB) Windows `.exe` installer using GitHub Actions (free, no local setup required).

## How to Generate Your `.exe` Online (5 Minutes)
1. Create a new public repository on GitHub (e.g. `agin-nepali-calendar-pc`).
2. Extract this ZIP and upload all files (including the `.github` folder) to the repository.
3. Open the **Actions** tab on GitHub -> click **Build Windows EXE** -> click **Run workflow**.
4. Wait ~4-6 minutes. When the green checkmark appears, open **Releases** on the right sidebar of your repo.
5. Copy the direct download link of `Agin Nepali Calendar_1.0.0_x64-setup.exe` and paste it into your download button on `agindhakal.com.np`.

## Customize the URL or Window Size
Edit `src-tauri/tauri.conf.json`:
- Change `"url"` to your exact widget/calendar URL if you want a clean headerless embed URL.
- Change `"width"` and `"height"` to adjust the desktop window size.
