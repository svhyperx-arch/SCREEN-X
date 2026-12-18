<div align="center">
<img src="Screen%20X/assets/icon.png" width="96" alt="<img width="2508" height="2508" alt="logo (2)" src="https://github.com/user-attachments/assets/2556d0df-dfc2-4252-bc24-af3e3ead1a78" />
" />
# SCREEN X

**Lightweight Native Rust Screen Recorder, Phone Mirroring & Livestream Studio for Windows**  
*Developed & maintained by **SVHYPER - X***

![Language](https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=for-the-badge&logo=windows)
![License](https://img.shields.io/badge/License-MIT-brightgreen?style=for-the-badge)

*Multi-scene GPU compositor, single-encode multistreaming, TikTok LIVE, and phone mirroring packed into one ultra-lightweight native executable—keeping frames on the GPU with minimal CPU/RAM overhead.*

</div>

---

## Preview

<img width="1366" height="768" alt="{D07B6A66-A546-4340-BF57-786D2DCFAC24}" src="https://github.com/user-attachments/assets/dbad6a54-1fc3-4d06-a31c-912da60f9c27" />

---

## Features

### Modern UI & Studio Workflow
- **Frameless macOS-Inspired Design:** Clean dark-mode interface with rounded window corners, interactive traffic-light controls, and customizable preview backdrop wallpaper.
- **Familiar OBS-Style Layout:** Dedicated **Scenes**, **Sources**, **Audio Mixer**, and **Controls** docks engineered for instant familiarity and zero bloat.
- **Real-Time Telemetry Bar:** Monitor live canvas resolution, FPS, zoom scale, available disk space, CPU usage, and recording/streaming timer directly from the workspace.
- **Anti-Capture Privacy Mode:** Built-in **Hide SCREEN X from screen capture** option keeps your studio window completely invisible during full-screen recordings or broadcasts.

### Scenes, GPU Compositor & Capture
- **Multi-Scene GPU Compositor (Direct3D 11):** Build scenes using Display, Window, Video Capture (Webcam), Image, Text, and Browser sources. Move, resize, crop, lock, and toggle visibility in real time with smooth scene transitions (*Fade*, etc.).
- **GPU Smooth Motion Blur:** Hardware-computed motion blur applied directly inside the GPU compositor for silky-smooth gameplay footage.
- **On-Demand Font Browser:** Search and download font families only when selected for a text source—keeping the standalone binary lightweight.
- **Headless Edge Browser Source:** Render web overlays (stream alerts, chat boxes, widgets) via a dedicated headless Microsoft Edge profile that closes cleanly alongside SCREEN X.

### Phone Mirroring
- **Built-In Mobile Capture:** Mirror your smartphone screen directly into your scenes with low-latency decoding pipelines supporting both **Easy RTMP** and **Android Pro (`scrcpy`)** modes—ideal for mobile gaming streams and tutorials without external capture apps.

### Streaming & Multistreaming
- **Single-Encode Multistreaming:** Broadcast simultaneously to multiple platforms from a single encode pass without multiplying GPU/CPU load. Built-in fault isolation ensures that if one target disconnects, all other streams stay live uninterrupted.
- **RTMP / RTMPS Support:** Built-in presets for major platforms alongside full Custom Server URL & Stream Key support.
- **Native TikTok LIVE Integration:** Sign in, configure your live room, and select your category or game tag directly inside SCREEN X.
- **Broadcast Resilience:** Precision bitrate control (`CBR`), custom keyframe intervals, automatic reconnect on network drops, configurable **Stream Delay** for competitive gaming, and confirmation prompts before starting or stopping a broadcast.

### Studio Audio Engine
- **AI Noise Suppression (RNNoise):** Built-in per-channel DSP with real-time microphone noise suppression to eliminate static, fan hum, and keyboard clicks.
- **Real-Time Audio Mixer & Monitoring:** Precision dB level meters, independent gain sliders, quick mute toggles, and audio monitoring routing to listen to any source live.
- **Multi-Track MP4 & Per-App Audio:** Record Desktop Audio, Mic/Aux, and individual applications onto separate audio tracks for effortless post-production editing.

### Hardware Encoding & Output
- **Next-Gen Hardware Codecs:** Supports **H.264**, **HEVC (H.265)**, and **AV1** via **NVIDIA NVENC**, **Intel Quick Sync**, and **AMD AMF** (Windows Media Foundation), with automatic GPU adapter selection and software fallback.
- **Instant Replay Buffer & Automation:** Save clutch highlights on demand (with optional auto-start at launch), auto-record when streaming, split long recordings automatically, and customize timestamped filename formats.
- **Crash-Safe Recording Repair:** Recordings interrupted by a crash or sudden power loss are automatically repaired on the next startup.
- **Auto Post-Record Upscaling (1440p / 4K):** Optional background upscaling via FFmpeg using **Lanczos scaling + CAS sharpening** right after a recording finishes.
- **Global Hotkeys & System Tray:** Control recording, pause, streaming, replay buffer, screenshots, and push-to-talk from inside any game. Tray icon displays live `REC` and `LIVE` status at a glance.

### Profiles, Security & Portability
- **Named Profiles:** Switch between complete streaming/recording setups instantly, with full profile import and settings export.
- **Encrypted Stream Keys:** Stream keys are encrypted at rest using **Windows DPAPI** (tied to your Windows account), never stored as plain text.
- **12 Interface Languages:** Supports English, Bahasa Indonesia, Español, Deutsch, Français, Italiano, Polski, Русский, 日本語, 简体中文, 繁體中文, and Português (Brasil).
- **True Portable Mode:** Place a `settings.json` file next to `screen-x.exe` to keep all configurations self-contained.

---

## Quick Start

1. Download the latest `screen-x.exe` from the [**Releases**](https://github.com/svhyperx-arch/SCREEN-X/releases) page.
2. Run `screen-x.exe` directly — no installation or administrator privileges required.
3. Add a source to your scene (e.g., **Display Capture** or **Video Capture Device**).
4. Click **Start Recording**, or open **Settings › Stream**, enter your server & stream key, and click **Start Streaming**.

---

## System Requirements

- **OS:** Windows 10 or Windows 11 (64-bit)
- **GPU:** DirectX 11 compatible GPU with hardware encoder recommended (**NVIDIA NVENC**, **Intel Quick Sync**, or **AMD AMF**; HEVC/AV1 support depends on GPU hardware)
- **Microsoft Edge:** Preinstalled on Windows (used for Browser Sources and TikTok LIVE sign-in)
- **FFmpeg *(Optional)*:** Required only for Auto Post-Record 1440p/4K Upscaling (place `ffmpeg.exe` next to `screen-x.exe`, add to `PATH`, or select its path in Settings)

---

## Building from Source

Requires **Rust (1.95+)** and **Visual Studio Build Tools** (*Desktop development with C++* workload).

```powershell
git clone [https://github.com/svhyperx-arch/SCREEN-X.git](https://github.com/svhyperx-arch/SCREEN-X.git)
cd "SCREEN-X/Screen X"
cargo build --release
