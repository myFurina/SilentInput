[English](../en/cli-and-config.md) | **简体中文** · [返回 README](../../README.zh-CN.md)

# CLI 命令与配置文件参考

除了桌面图形界面（`silentinput gui`），电脑端还提供完整的命令行工具 `silentinput`，支持全部后台管理、密钥管理、访问控制与触控板调优遥测功能，界面语言自动跟随配置或系统环境（简体中文 / 繁体中文 / 英文 / 波兰语）。

---

## 一、CLI 命令总览

### 1. 服务生命周期

| 命令 | 别名 | 说明 |
| :--- | :--- | :--- |
| `silentinput`（无参数） | — | 输出当前状态并打印命令帮助 |
| `silentinput start` | `up` | 启动 `silentinput.service` 后台服务 |
| `silentinput stop` | `down` | 停止后台服务 |
| `silentinput restart` | `reload` | 重启后台服务 |
| `silentinput status` | `info` | 显示服务状态、进程 PID、监听模式、本机 IP、密钥有效期、USB 设备、活跃连接与临时屏蔽清单 |
| `silentinput logs` | — | 实时查看服务日志输出 |
| `silentinput gui` | — | 启动桌面图形控制中心（`silentinput-gui`） |
| `silentinput autostart [on\|off]` | — | 查看或开关 `systemd --user` 开机自启 |
| `silentinput version` | `v` | 显示版本号 |

### 2. 配对、加密与传输

| 命令 | 说明 | 示例 |
| :--- | :--- | :--- |
| `silentinput qr` | 在终端打印带配对信息的二维码 | `silentinput qr` |
| `silentinput token` | 查看当前密钥与剩余有效期 | `silentinput token` |
| `silentinput token --reset` | 立即生成新的 256-bit 密钥 | `silentinput token --reset` |
| `silentinput token --expire <MODE>` | 设置轮换周期（`1h` / `24h` / `7d` / `never`） | `silentinput token --expire 7d` |
| `silentinput token --qr` | 显示密钥的同时在终端打印二维码 | `silentinput token --qr` |
| `silentinput tls [on\|off]` | 查看或开关 WSS TLS 传输加密（切换后重启生效） | `silentinput tls on` |
| `silentinput udp [on\|off]` | 查看或开关 `53318/udp` 鼠标通道 | `silentinput udp on` |
| `silentinput bluetooth` (`bt`) | 查看本机蓝牙适配器状态与系统已配对设备 | `silentinput bt` |

### 3. 活跃连接与 IP 屏蔽管理

| 命令 | 说明 | 示例 |
| :--- | :--- | :--- |
| `silentinput kick <ID\|all>` | 断开指定连接 ID（可先用 `silentinput status` 查看 ID）或全部活跃连接 | `silentinput kick 3` |
| `silentinput block <IP>` | 临时屏蔽指定 IP 并断开其活跃会话（重启服务清空） | `silentinput block 192.168.1.50` |
| `silentinput block -p <IP>` | 永久加入 `blacklist` 并立即踢下线（`--permanent`） | `silentinput block -p 192.168.1.50` |
| `silentinput unblock <IP\|all>` | 解除单个或全部临时屏蔽 IP | `silentinput unblock all` |
| `silentinput unblock -p <IP\|all>` | 从永久黑名单移除指定 IP 或清空永久黑名单 | `silentinput unblock -p 192.168.1.50` |

### 4. 触控板遥测与重放

| 命令 | 说明 | 示例 |
| :--- | :--- | :--- |
| `silentinput stats` | 查看当前实时帧间隔、p50/p95/p99 延迟、抖动与丢帧统计 | `silentinput stats` |
| `silentinput stats --reset` | 查看后重置统计计数 | `silentinput stats --reset` |
| `silentinput stats --json` | 以 JSON 格式输出遥测快照 | `silentinput stats --json` |
| `silentinput stats --record <PATH>` | 开始将原始/重采样触控轨迹录制到指定文件 | `silentinput stats --record /tmp/trace.jsonl` |
| `silentinput stats --stop-record` | 停止轨迹录制 | `silentinput stats --stop-record` |
| `silentinput stats --replay <PATH>` | 离线回放录制的轨迹并对比重采样前后的指标 | `silentinput stats --replay /tmp/trace.jsonl` |

### 5. 安装与重置

| 命令 | 说明 |
| :--- | :--- |
| `silentinput install` | 安装/修复 systemd 用户服务及环境集成 |
| `silentinput reset` | 恢复默认配置（`localhost_only`、密钥 1 小时轮换、生成新密钥、重置默认白名单）并重启服务 |
| `silentinput uninstall` | 卸载（若通过 apt/dnf/pacman 安装则提示对应的包管理器卸载命令） |

---

## 二、配置文件 `~/.config/silentinput/config.json`

所有桌面设置与命令行修改都会持久化在 `~/.config/silentinput/config.json`（权限 `0600`，未知字段会被自动保留以保证前向兼容）。

| 字段 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `port` | `u16` | `53318` | TCP/WSS 与 UDP 鼠标服务监听端口 |
| `auth_token` | `string` | 自动生成 `si_...` | 256-bit 配对密钥 |
| `token_created_at` | `f64` | 当前时间戳 | 密钥创建时间（Unix 秒） |
| `token_expire_mode` | `string` | `"1h"` | 密钥轮换策略：`1h`、`24h`、`7d`、`never` |
| `enable_tls` | `bool` | `true` | 是否开启 WSS TLS 加密 |
| `allow_usb_unauthenticated` | `bool` | `true` | 是否允许 `127.0.0.1` / `::1`（USB 转发）免密接入 |
| `restore_clipboard` | `bool` | `true` | 「应用」模式粘贴完成后是否恢复电脑原剪贴板内容 |
| `allow_clipboard_read` | `bool` | `true` | 是否允许已连接手机端读取电脑剪贴板 |
| `enable_udp_mouse` | `bool` | `true` | 是否启用 `53318/udp` 加密鼠标通道（关闭后局域网仅用 TCP） |
| `access_control_mode` | `string` | `"localhost_only"` | 访问控制模式：`localhost_only`、`whitelist`、`blacklist`、`all` |
| `whitelist` | `string[]` | `["127.0.0.1", "10.*", "192.168.*", "100.64.0.0/10", "172.16.0.0/12"]` | IP 白名单规则（支持单 IP、`*` 通配符与 CIDR） |
| `blacklist` | `string[]` | `[]` | 永久 IP 黑名单（无论当前处于何种模式均优先拦截） |
| `blocked_bluetooth_devices` | `string[]` | `[]` | 永久屏蔽的蓝牙 MAC 列表（如 `["AA:BB:CC:DD:EE:FF"]`，独立于 IP 模式） |
| `gui_language` | `string` | `"system"` | 界面语言：`system`、`zh`、`zh-hant`、`en`、`pl` |
| `gui_theme` | `string` | `"system"` | 外观模式：`system`、`light`、`dark` |
| `gui_light_theme_preset` | `string` | `"default_light"` | 浅色主题预设（7 款：`default_light`、`legacy_light`、`catppuccin`、`everforest`、`gruvbox_material`、`one_light`、`solarized_light`） |
| `gui_dark_theme_preset` | `string` | `"default_dark"` | 深色主题预设（12 款：`default_dark`、`legacy_dark`、`catppuccin`、`dracula`、`everforest`、`gruvbox_material`、`monokai`、`nord`、`one_dark_pro`、`tokyo_night`、`solarized_dark`、`vesper`） |

---

## 三、关键文件路径一览

| 用途 | 路径 |
| :--- | :--- |
| 配置与密钥 | `~/.config/silentinput/config.json` |
| 自签名 TLS 证书与私钥 | `~/.config/silentinput/cert.pem`、`~/.config/silentinput/key.pem` |
| 控制 Unix Socket | `~/.config/silentinput/control.sock` |
| 服务日志与轮转备份 | `~/.config/silentinput/silentinput.log`、`silentinput.log.1` |
| 守护进程 PID | `~/.config/silentinput/silentinput.pid` |
| systemd 用户服务单元 | `~/.config/systemd/user/silentinput.service` |
| `/dev/uinput` udev 授权规则 | `/etc/udev/rules.d/60-silentinput-uinput.rules` |
