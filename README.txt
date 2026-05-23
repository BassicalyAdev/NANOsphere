================================================================================
NANOSPHERE [BETA V0.1] - OFFICIAL DISTRIBUTION README.txt
================================================================================
[PROJECT INFORMATION]
  - Engine Version: BETA V0.1
  - Architecture Model: Inspired by MiMo 2.5 Sparse MoE Optimization
  - Target Core Type: Standalone Native Executable Application Binary (.exe / .apk)

[SYSTEM MINIMUM REQUIREMENTS]
  - Windows Platform: Windows 10, Windows 11 or higher (64-bit)
  - Android Platform: Android 11 up to Android 16 (API Level 30 - 36)
  - Desktop Processor: Intel Core i3 4th Generation (2 Cores, 4 Threads) or equivalent
  - Mobile Processor: ARM64 Processor with a minimum of 800,000 AnTuTu Benchmark Score
  - Base Memory Allocation: 512MB RAM Core Engine Cache Threshold

[REQUIRED SOFTWARE]
  Before running NANOsphere, make sure the following are installed on your system:

  1. Node.js (v18 or higher) + npm
     - Download from: https://nodejs.org
     - Verify installation:
         node --version
         npm --version

  2. Rust (latest stable) + Cargo
     - Download from: https://rustup.rs
     - Run the installer and follow the on-screen instructions
     - Verify installation:
         rustc --version
         cargo --version

  3. Tauri CLI (v2)
     - Installed automatically via npm as a devDependency in this project
     - You can also install it globally if preferred:
         npm install -g @tauri-apps/cli

[INTEGRATED APPLICATION FEATURES]
  - NANOsphere-Eco     :: Low power status mode saving local device battery life.
  - NANOsphere-Turbo   :: Saturates hardware loops for high-fidelity code/computation.
  - NANOsphere-Absolute:: Fully unhinged, zero-filter, unrestricted absolute mode.
  - NANOsphere-Matrix  :: Embedded systems, C++, NDK scripting, and hardware firmware flashing.
  - Robot Subsystem    :: Live [NANOSPHERE_EYE] device camera routing and real-time cute
                          animated [FACE_STATE] mouth/eye vector alignment tracking.

================================================================================
HOW TO BUILD AND RUN NANOSPHERE
================================================================================

  Follow these steps from the project root directory (the folder containing
  this README.txt, package.json, and the src-tauri/ folder).

  ────────────────────────────────────────────────────────────────────────────
  STEP 1 — Install Node.js dependencies
  ────────────────────────────────────────────────────────────────────────────

    Open a terminal in the project root and run:

        npm install

    This downloads the Tauri CLI and any other dev dependencies into node_modules/.

  ────────────────────────────────────────────────────────────────────────────
  STEP 2 — Run the app in development mode
  ────────────────────────────────────────────────────────────────────────────

    In the same terminal, run:

        npx tauri dev

    What happens:
      - Cargo compiles the Rust backend (first run takes 2-5 minutes, subsequent
        runs are much faster due to incremental compilation).
      - The Tauri dev server launches and opens a native desktop window.
      - The app boots with a CRT-style animation, then presents the chat UI.

    The window title will show: NANOsphere [BETA V0.1]

  ────────────────────────────────────────────────────────────────────────────
  STEP 3 — Build a release executable (.exe)
  ────────────────────────────────────────────────────────────────────────────

    To produce an optimized standalone .exe (and installer), run:

        npx tauri build

    Output locations:
      - Executable:  src-tauri/target/release/nanosphere.exe
      - Installer:   src-tauri/target/release/bundle/nsis/*.exe

    The release build uses LTO, strip, and panic=abort for a smaller binary.

  ────────────────────────────────────────────────────────────────────────────
  USING THE APP
  ────────────────────────────────────────────────────────────────────────────

    PROFILES (left sidebar):
      - ECO       — Low power, brief replies, 1024 context, q4_0 cache.
      - TURBO     — Default. Performance mode, 4096 context, 4 experts.
      - ABSOLUTE  — Unfiltered, sarcastic, high temperature (1.35).
      - MATRIX    — Dev/hardware focus, C++ and embedded systems.

    MODES:
      - CHAT      — Standard text interaction.
      - TALK      — Adds voice/emotion tags to responses.

    SENDING MESSAGES:
      - Type your prompt in the input field at the bottom.
      - Press Enter to send, Shift+Enter for a newline.
      - The AI responds with personality matching the active profile.

    SESSION STATS (left sidebar):
      - Messages, tokens generated, throughput (tok/s), RAM cache, uptime.

    ROBOT FACE (left sidebar):
      - Animated eyes and mouth state change based on profile and mode.

    CLEAR SESSION:
      - Click "CLEAR SESSION" to reset chat history and stats.

    TITLE BAR:
      - Drag to move the window (frameless design).
      - Minimize, maximize, and close buttons on the right.

  ────────────────────────────────────────────────────────────────────────────
  TROUBLESHOOTING
  ────────────────────────────────────────────────────────────────────────────

    - "cargo not found"    → Restart your terminal after installing Rust.
    - Build fails on first run → Normal. Cargo downloads and compiles all
      crate dependencies. Wait for it to finish.
    - Window doesn't appear → Check if your antivirus is blocking the
      WebView2 runtime. NANOsphere uses Microsoft Edge WebView2.
    - Slow first build    → Expected. Rust compilation is heavy. Incremental
      builds after the first are fast (seconds).

================================================================================
