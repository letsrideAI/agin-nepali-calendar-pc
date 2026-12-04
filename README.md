# Agin Nepali Calendar — Windows & macOS Desktop Widget

A lightweight (~4–8 MB) Bikram Sambat (BS) calendar and live Nepal Standard Time (NPT) desktop widget for **Windows 11, Windows 10, and macOS (Apple Silicon M1–M4 & Intel)**, built with Tauri and powered by [agindhakal.com.np](https://agindhakal.com.np/).

## Official Links

- **Download for Windows & MacBook:** [agindhakal.com.np/nepali-calendar-widget-for-pc/](https://agindhakal.com.np/nepali-calendar-widget-for-pc/)
- **Today's Nepali Date & Tithi:** [agindhakal.com.np/today-nepali-date/](https://agindhakal.com.np/today-nepali-date/)
- **Website Embed Widget & API:** [agindhakal.com.np/nepali-date-widget/](https://agindhakal.com.np/nepali-date-widget/)

## Key Features

- **Cross-Platform Desktop Support:** Native lightweight installers for Windows 11/10 (`.exe`) and Universal macOS (`.dmg` for Apple Silicon M1–M4 & Intel MacBooks).
- **4 Switchable Widget Styles:** Header Pill, Date & Clock Card, Monthly BS Calendar, and Top/Footer Ticker.
- **Desktop Pin Mode:** Switch between **Desktop Only (Behind Apps)** and **Float Above Apps**.
- **System Tray & Menu Bar Integration:** Minimize to the Windows System Tray or macOS Menu Bar to show/hide, refresh, or quit anytime.
- **Launch on Startup:** Built-in auto-start toggle inside the `⚙` settings menu.
- **Customization & Utilities:** Clean White, Deep Green, and Dark themes; Nepali, English, and Bilingual modes; 12h/24h/Date-Only clock options; opacity slider (50%–100%); scale selector (85%–115%); and one-click Nepali date copy (`📋`).
- **Offline-Safe & Live Server-Synced:** Automatically syncs updated BS dates, Tithi, holidays, and NPT from `agindhakal.com.np` hourly and at midnight NPT without rebuilding the app, and preserves the current display if you click refresh (`↻`) while offline.

## Installation Notes

- **Windows (SmartScreen):** If Windows displays *"Windows protected your PC"* on first run, click **More info → Run anyway**.
- **macOS (Gatekeeper):** Drag **Agin Nepali Calendar** into **Applications**. If macOS blocks the unsigned app, open **System Settings → Privacy & Security → Open Anyway**. If macOS reports the app *"is damaged"*, run this once in Terminal:
  ```bash
  xattr -cr "/Applications/Agin Nepali Calendar.app"
