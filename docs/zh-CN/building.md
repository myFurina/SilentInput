[English](../en/building.md) | **简体中文** · [返回 README](../../README.zh-CN.md)

# 从源码构建与运行测试

本仓库为前后端同库管理：
- `pc-daemon-rs/`：Rust Workspace，包含核心库 `silentinput-core`、守护进程 `silentinput-daemon`、CLI `silentinput-cli` 与基于 Iced 0.14 的桌面界面 `silentinput-gui`。
- `app/`：Android 客户端（Kotlin + Jetpack Compose + Gradle）。

---

## 一、构建电脑端（Rust）

### 环境依赖
- Rust 工具链（`cargo` / `rustc`，2021 edition）
- Linux 开发与运行期依赖（如 Wayland/X11 开发库及构建依赖）

### 运行全量单元测试

```bash
cd pc-daemon-rs
cargo test --workspace
```

### 编译 Release 二进制

```bash
cd pc-daemon-rs
cargo build --release --workspace
```

编译产物位于 `pc-daemon-rs/target/release/`：
- `silentinput-daemon`（后台守护进程）
- `silentinput-gui`（桌面控制中心）
- `silentinput`（CLI 管理工具）

### 替换本地已安装的二进制并重启服务

```bash
install -m 755 pc-daemon-rs/target/release/silentinput-daemon ~/.local/bin/silentinput-daemon
install -m 755 pc-daemon-rs/target/release/silentinput-gui ~/.local/bin/silentinput-gui
install -m 755 pc-daemon-rs/target/release/silentinput ~/.local/bin/silentinput
systemctl --user restart silentinput.service
```

---

## 二、构建手机端（Android）

### 环境依赖
- **JDK 17**（见 `app/build.gradle.kts` 中的 `JavaVersion.VERSION_17`）
- Android SDK：
  - `compileSdk`: `36`
  - `targetSdk`: `34`
  - `minSdk`: `28`（Android 9+）

### 运行单元测试与构建 Debug APK

推荐附带 `--no-daemon` 运行 Gradle，避免构建完成后在内存中长期驻留后台守护进程：

```bash
./gradlew --no-daemon testDebugUnitTest assembleDebug --stacktrace
```

生成的安装包路径为 `app/build/outputs/apk/debug/app-debug.apk`。

### 运行 Android Lint 检查

```bash
./gradlew --no-daemon lintDebug --stacktrace
```

### 安装到已连接手机

```bash
adb devices
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

### 构建带签名的 Release APK（可选）

`app/build.gradle.kts` 支持通过环境变量注入发布签名配置（`VERSION_NAME` / `VERSION_CODE` 亦可传入）：

```bash
export SIGNING_STORE_FILE=/path/to/release.keystore
export SIGNING_STORE_PASSWORD=...
export SIGNING_KEY_ALIAS=...
export SIGNING_KEY_PASSWORD=...
./gradlew --no-daemon assembleRelease
```

---

## 三、提交前建议的完整检查

在本地同时修改过桌面端和手机端后，可以执行以下两条命令完成全部验证：

```bash
cargo test --manifest-path pc-daemon-rs/Cargo.toml --workspace
./gradlew --no-daemon testDebugUnitTest lintDebug assembleDebug
```
