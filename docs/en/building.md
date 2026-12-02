**English** | [简体中文](../zh-CN/building.md) · [Back to README](../../README.md)

# Building & Testing from Source

Both components live in this repository:
- `pc-daemon-rs/`: Rust workspace (`silentinput-core`, `silentinput-daemon`, `silentinput-cli`, and the Iced 0.14 desktop `silentinput-gui`).
- `app/`: Android client (Kotlin + Jetpack Compose + Gradle).

---

## 1. Linux PC Daemon & GUI (Rust)

### Prerequisites
- Rust toolchain (`cargo` / `rustc`, 2021 edition)
- Standard Linux build dependencies for Wayland/X11 GUI windows

### Run All Unit Tests

```bash
cd pc-daemon-rs
cargo test --workspace
```

### Build Release Binaries

```bash
cd pc-daemon-rs
cargo build --release --workspace
```

Outputs are written to `pc-daemon-rs/target/release/`:
- `silentinput-daemon`
- `silentinput-gui`
- `silentinput`

### Install Locally & Restart User Service

```bash
install -m 755 pc-daemon-rs/target/release/silentinput-daemon ~/.local/bin/silentinput-daemon
install -m 755 pc-daemon-rs/target/release/silentinput-gui ~/.local/bin/silentinput-gui
install -m 755 pc-daemon-rs/target/release/silentinput ~/.local/bin/silentinput
systemctl --user restart silentinput.service
```

---

## 2. Android Client

### Prerequisites
- **JDK 17** (`JavaVersion.VERSION_17` in `app/build.gradle.kts`)
- Android SDK:
  - `compileSdk`: `36`
  - `targetSdk`: `34`
  - `minSdk`: `28` (Android 9+)

### Run Unit Tests & Build Debug APK

Passing `--no-daemon` prevents Gradle background daemons from remaining resident in memory after the build:

```bash
./gradlew --no-daemon testDebugUnitTest assembleDebug --stacktrace
```

Output APK: `app/build/outputs/apk/debug/app-debug.apk`.

### Run Android Lint

```bash
./gradlew --no-daemon lintDebug --stacktrace
```

### Install to a Connected Device

```bash
adb devices
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### Signed Release Build (Optional)

`app/build.gradle.kts` reads release signing and version metadata from environment variables:

```bash
export SIGNING_STORE_FILE=/path/to/release.keystore
export SIGNING_STORE_PASSWORD=...
export SIGNING_KEY_ALIAS=...
export SIGNING_KEY_PASSWORD=...
./gradlew --no-daemon assembleRelease
```

---

## 3. Full Verification Before Committing

```bash
cargo test --manifest-path pc-daemon-rs/Cargo.toml --workspace
./gradlew --no-daemon testDebugUnitTest lintDebug assembleDebug
```
