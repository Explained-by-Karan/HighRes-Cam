# HighRes by Karan

A modernized Windows 11 virtual webcam app built for clean **720p / 1080p / 1440p NV12** output from HDMI capture cards, DSLR/mirrorless cameras, and any attached webcam. Works seamlessly with OBS Studio, Zoom, Discord, Microsoft Teams, Google Meet, and web browsers.

> Customized and rebranded from the open-source Viewfinder project (MIT License).

## Key Features
- **High-Res Output:** Native **720p**, **1080p**, and **1440p (2K) NV12** virtual camera output at 30 fps.
- **Universal Camera Input:** Supports HDMI capture cards, DSLR/mirrorless cameras (such as the Canon EOS 200D Mark II), USB webcams, and built-in cameras.
- **Studio Dark UI:** Modernized Midnight Navy & Electric Cyan interface with rounded cards, custom vector icons, and a redesigned **HighRes by Karan** brand mark.
- **RTX Video Effects:** Supports NVIDIA VideoSuperRes noise reduction, super resolution, hot-pixel repair, and exposure/framing controls.
- **Studio Telemetry:** Real-time frame budget bar, live camera/output status tiles, and a studio histogram.
- **Hotkeys:** `Ctrl+Alt+H` to hide/show the camera and `Ctrl+Alt+F` to trigger autofocus.

## Follow & Subscribe
Enjoying **HighRes**? Subscribe to **KarranExplains** on YouTube for more tech fixes, AI workflows, and PC guides:

[![Subscribe on YouTube](https://img.shields.io/badge/Subscribe_on_YouTube-KarranExplains-FF0000?style=for-the-badge&logo=youtube&logoColor=white)](https://www.youtube.com/@KarranExplains)

## Quick Setup (Windows 11)
1. Build the release binaries with Rust:
   ```powershell
   cargo build --release --locked
