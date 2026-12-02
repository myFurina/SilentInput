[English](README.md) | **简体中文**

适用于 **Linux（Wayland / X11 / 无桌面纯终端）** 的远程输入工具：PC 端由 **Rust** 后台服务与基于 **Iced** 的桌面控制界面组成（不依赖 Python 或 GTK 运行时），手机端为 **Android（Jetpack Compose）** 客户端，提供文本传输、多指触控板与全功能键盘能力。

> [!NOTE]
> 本项目基于 **GNU GPL-3.0** 协议开源，仅在本仓库 [Releases 页面](https://github.com/myFurina/SilentInput/releases) 提供官方发布包。

---

## 界面预览

### 手机端（Android）

<table>
  <tr>
    <td align="center"><img src="docs/images/android-text.png" width="190" alt="文本页" /><br /><sub><b>文本发送 & 内嵌触控区</b></sub></td>
    <td align="center"><img src="docs/images/android-trackpad.png" width="190" alt="触控板页" /><br /><sub><b>多指触控板 & 快捷修饰键</b></sub></td>
    <td align="center"><img src="docs/images/android-trackpad-tuning.png" width="190" alt="触控手感调参" /><br /><sub><b>分项手感调参面板</b></sub></td>
    <td align="center"><img src="docs/images/android-keyboard.png" width="190" alt="键盘页" /><br /><sub><b>键盘页 & 迷你全键盘</b></sub></td>
  </tr>
</table>

<table>
  <tr>
    <td align="center"><img src="docs/images/android-settings.png" width="190" alt="手机端设置" /><br /><sub><b>连接管理 · 主题 · 设置</b></sub></td>
    <td align="center"><img src="docs/images/android-keyboard-landscape.png" width="460" alt="横屏全键盘" /><br /><sub><b>横屏全键盘模式</b></sub></td>
  </tr>
</table>

### 电脑端控制中心（Linux · Iced）

<table>
  <tr>
    <td align="center"><img src="docs/images/pc-home.png" width="260" alt="电脑端主页" /><br /><sub><b>配对二维码 & 活跃连接管控</b></sub></td>
    <td align="center"><img src="docs/images/pc-settings.png" width="260" alt="电脑端设置" /><br /><sub><b>访问控制 & 外观语言</b></sub></td>
    <td align="center"><img src="docs/images/pc-more-settings.png" width="260" alt="电脑端更多设置" /><br /><sub><b>安全、传输、剪贴板与维护</b></sub></td>
  </tr>
</table>

---

## 文档目录

| 文档 | 内容摘要 |
| :--- | :--- |
| [快速上手](docs/zh-CN/quick-start.md) | 首次安装后的三种连接路径（USB / Wi-Fi & Tailscale / 蓝牙）与页面功能一览 |
| [网络、防火墙与访问控制](docs/zh-CN/networking-and-access.md) | `53318` 端口说明、`firewalld`/`ufw` 放行命令、Tailscale 跨网使用、黑白名单与蓝牙屏蔽规则 |
| [常见问题排查](docs/zh-CN/troubleshooting.md) | `/dev/uinput` 权限、剪贴板工具、局域网/USB/蓝牙排障与 TOFU 证书指纹变化处理 |
| [安全与隐私架构](docs/zh-CN/security.md) | 零云端直连、256-bit 密钥轮换、WSS TLS + TOFU 指纹钉扎、UDP AEAD 加密与密码防截屏 |
| [CLI 与配置参考](docs/zh-CN/cli-and-config.md) | 全部 `silentinput` 子命令、`config.json` 配置字段与本机文件权限路径说明 |
| [从源码构建与测试](docs/zh-CN/building.md) | 编译并测试 Rust PC 端与 Android 客户端的步骤 |

---

## 主要功能

- **三种连接方式**：
  - **USB（`adb reverse`）**：通过 `adb reverse tcp:53318 tcp:53318` 进行本地免密转发，后台通过 ADB TCP 协议自动监听设备；若在 `systemd --user` 下使用非默认 `ANDROID_ADB_SERVER_PORT`，可持久化配置在 `~/.config/environment.d/adb.conf`。
  - **局域网 / Tailscale（`WebSocket / WSS` + `UDP`）**：`53318/tcp` 用于控制指令、认证与文本传输；`53318/udp` 作为 AES-256-GCM 加密二进制通道传输指针、滚轮与多指触控数据（含 2 帧 FEC 丢包恢复，被防火墙拦截时自动回退至 `TCP_NODELAY` WebSocket）。支持桌面 GUI / `silentinput qr` 扫码配对、常用主机管理、Android Keystore 密钥存储、TOFU 证书指纹钉扎与 TLS 开关。
  - **蓝牙（`RFCOMM`）**：系统完成一次蓝牙配对后即可在 App 内直连，不依赖蓝牙网络共享。

- **桌面控制中心与连接管控**：
  - 实时查看活跃连接（USB / LAN · UDP / LAN · TCP / 蓝牙）与连接时长，支持 **仅断开**、**断开并临时/永久屏蔽（LAN IP 与蓝牙 MAC 独立管理）** 以及 **断开并一键轮换密钥**。
  - 简洁分组的设置与「更多设置」二级页，支持密钥有效期、剪贴板隐私保护、`UDP 鼠标通道` 开关、本机 IP 一键复制及服务生命周期维护。

- **触控板与移动调参**：
  - **自动协商多指触控板（`uinput` MT Protocol B）**：在支持的 Linux 环境下创建 `400mm × 400mm` 虚拟触摸板设备，支持双指滚动、双指捏合缩放及三指桌面手势（`125Hz` 节律平滑），并自动适配相对鼠标模式（`REL_WHEEL_HI_RES` 高分辨率滚轮、双击拖拽、三指快捷键与垂直惯性滚动）。
  - **桌面多选与快捷栏**：顶部集成 **`Ctrl` / `Shift` 按住锁**（配合滑鼠拖拽框选或点按多选文件）、**框选拖拽**、**截屏** 与 **手感预设面板**（切后台或断连自动释放按键，避免卡键）。
  - **分项调参面板**：提供 4 组预设（**精准 / 均衡 / 疾速 / 直出**）与三大分类共 18 项参数（基础 / 曲线 / 校正，含防甩尾、滚轮锁轴、边缘防误触与前瞻速度预测）。
  - **360° 重力纠偏** *（手动开关）*：通过重力传感器（不支持时回退至低通滤波加速度计）按 `-180° ~ +180°` 旋转整块触控板坐标系，平放桌面保持稳定，退入后台自动注销监听。

- **键盘页**：常用快捷键、可配置输入法切换键、可锁定修饰键（`Ctrl` / `Alt` / `Shift` / `Win`）、大尺寸可连发方向键、可折叠迷你全键盘（`A–Z` / `0–9` / `F1–F12` / 导航键）以及横屏全键盘模式。

- **文本页**：支持三种输入方式——**终端**（`Ctrl+Shift+V`）、**应用**（`Ctrl+V` 并在发送后自动还原电脑剪贴板原内容）与 **直打**（Wayland / X11 / 无桌面纯终端逐键发送）；支持读取电脑剪贴板、快捷编辑键条、常用短语管理、可选内嵌快捷触控区与防截屏 **密码模式**（`FLAG_SECURE`）。

- **多语言、多主题与触感反馈**：双端均支持 **简体中文 / 繁體中文 / English / Polski**、**跟随系统 / 浅色 / 深色** 三态外观、**7 款浅色 + 12 款深色配色**，手机端支持可控**按键振动**（开启时作用于按键、触控板与直打/文本交互反馈）。

---

## 安装手机端 APK

1. 前往 [Releases 页面](https://github.com/myFurina/SilentInput/releases)。
2. 下载 **`app-release.apk`** 并安装（Android 9+，使用固定签名密钥，后续版本可直接覆盖更新）。

## 安装电脑端（Linux）

### 方式一：发行版原生包（`amd64` / `arm64`）

不依赖 Python 或 GTK 运行时，从 [Releases 页面](https://github.com/myFurina/SilentInput/releases) 下载对应安装包：

* **Debian / Ubuntu**：
  ```bash
  sudo apt install ./silentinput_*.deb
  systemctl --user enable --now silentinput
  # 卸载：sudo apt remove silentinput
  ```
* **Fedora / RHEL**：
  ```bash
  sudo dnf install ./silentinput-*.rpm
  systemctl --user enable --now silentinput
  # 卸载：sudo dnf remove silentinput
  ```
* **Arch Linux**：
  ```bash
  sudo pacman -U ./silentinput-*.pkg.tar.zst
  systemctl --user enable --now silentinput
  # 卸载：sudo pacman -R silentinput
  ```

### 方式二：安装脚本（兼容 Bluefin / Silverblue 等不可变系统）

脚本会自动识别发行版与架构：Debian/Ubuntu/Fedora 安装对应的 `.deb` / `.rpm` 包；`ostree` 不可变系统或 Arch/openSUSE 解压预编译的 `silentinput-linux-*.tar.gz` 二进制归档（无需 Cargo 编译环境或重启），并协助检查安装 `wl-clipboard` / `xclip` / `adb` 与 `uinput` 权限规则：

```bash
curl -fsSL https://raw.githubusercontent.com/myFurina/SilentInput/main/pc-daemon/install.sh | bash
```

或在本地仓库目录执行：

```bash
cd pc-daemon
bash install.sh
```

---

## 常用 CLI 速览

```bash
silentinput status              # 查看运行状态、IP、端口、连接数与屏蔽列表
silentinput qr                  # 在终端输出局域网配对二维码
silentinput gui                 # 打开桌面图形控制界面
silentinput bluetooth           # 查看本机蓝牙适配器与已配对设备
silentinput kick <ID|all>       # 断开指定或全部活跃连接
silentinput block [-p] <IP>     # 临时或永久（-p）屏蔽指定 IP
silentinput unblock [-p] <IP|all> # 解除 IP 屏蔽
silentinput tls on|off          # 开关 WSS TLS 传输加密
silentinput udp on|off          # 开关 UDP 鼠标通道
silentinput stats               # 查看触控板采样延迟、抖动与丢包统计
```

更多子命令与 `config.json` 说明请见 [CLI 与配置参考](docs/zh-CN/cli-and-config.md)。如要完全清理本地配置、密钥与 TLS 证书，可执行 `rm -rf ~/.config/silentinput`。

## 开源协议

本项目基于 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 协议开源。
