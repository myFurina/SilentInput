[English](../en/troubleshooting.md) | **简体中文** · [返回 README](../../README.zh-CN.md)

# 常见问题排查

遇到异常时，先用下面这条命令查看当前监听状态、最近日志和输入统计：

```bash
silentinput status
silentinput logs
```

---

## 1. 触控板或快捷键无反应（`/dev/uinput` 权限问题）

### 症状
手机端能连上桌面端，但移动鼠标、按键或滚动完全没反应，日志中出现 `Permission denied` 或 `/dev/uinput` 打开失败。

### 原因与解决
Linux 创建虚拟键盘与虚拟多指触摸板需要当前用户对 `/dev/uinput` 拥有读写权限。

1. 检查当前权限：
   ```bash
   ls -l /dev/uinput
   ```
2. 写入或恢复官方 udev 规则（与 `pc-daemon/packaging/60-silentinput-uinput.rules` 一致）：
   ```bash
   echo 'KERNEL=="uinput", MODE="0660", GROUP="input", TAG+="uaccess"' | sudo tee /etc/udev/rules.d/60-silentinput-uinput.rules
   sudo udevadm control --reload-rules
   sudo udevadm trigger /dev/uinput
   ```
3. 如果你当前在无图形会话（headless TTY）下运行，`uaccess` 不会自动生效，请将当前用户加入 `input` 用户组并重新登录：
   ```bash
   sudo usermod -aG input "$USER"
   ```
4. 重启后台服务验证：
   ```bash
   silentinput restart
   ```

---

## 2. 文本页发送后没粘贴 / 剪贴板读取失败

### 症状
- **终端 / 应用模式**发送文字后，目标窗口只收到一次没内容的闪烁，或提示剪贴板不可用。
- 手机端点击「读剪贴板」提示电脑端不可用或无权限。

### 排查步骤
1. **确认剪贴板工具已安装**：
   - **Wayland**：需安装 `wl-clipboard`（提供 `wl-copy` / `wl-paste`）。
   - **X11**：需安装 `xclip`（或作为补充装上 `xsel`）。
2. **纯终端（TTY）或某些不接受粘贴的窗口**：
   把手机文本页的输入模式切换为 **「直打」**，SilentInput 会直接逐键注入字符（支持换行），不经过剪贴板。
3. **「读剪贴板」权限开关**：
   检查电脑端控制中心 → **设置 → 更多设置 → 剪贴板与 USB**，确认 **「允许手机读取电脑剪贴板」** 处于开启状态。
4. **粘贴后剪贴板保留机制**：
   「应用」模式下默认开启「粘贴后还原剪贴板」，会在约 250ms–400ms 后自动还原你电脑原本的剪贴板内容（包括图片等多媒体格式）。

---

## 3. 局域网 / Tailscale 扫码或连接超时

### 排查清单
1. **检查访问模式是否仍是默认的「仅限本机」**：
   桌面端刚安装时默认 `localhost_only`（不监听局域网网卡）。请打开控制中心 → **设置 → 访问模式 → 改为「白名单」**，或在主机首页点黄色提示条一键跳转。
2. **检查防火墙端口 `53318/tcp` 与 `53318/udp`**：
   参照 [网络、防火墙与访问控制](networking-and-access.md) 放行端口。
3. **检查连接了哪个 IP**：
   如果电脑同时存在 Docker/虚拟机网桥、物理网卡与 Tailscale 网卡，可以在桌面端 **设置 → 更多设置 → 本机 IP** 查看实际列出的局域网 IP，确认手机与电脑在同一个可达网段（并且电脑端白名单包含了手机的来源 IP）。
4. **是否被临时/永久黑名单拦截**：
   运行 `silentinput status` 查看「当前临时屏蔽 IP」及「访问控制」里的永久黑名单，确认没有误把自己手机的 IP 拉黑。

---

## 4. 移动鼠标偶尔卡顿或 UDP 提示回退 TCP

- 说明手机与电脑之间 **UDP `53318/udp`** 不通或被路由器/防火墙丢包拦截。
- SilentInput 会自动无缝降级到 `TCP_NODELAY` WebSocket 继续工作，**不会断连**。
- 如果你确定当前网络环境拦截 UDP 或对 UDP 严重限速，可以在电脑端开启：`silentinput udp off`（或打开设置关闭「UDP 鼠标通道」），以后跳过 UDP 探测直接用 TCP；网络恢复后可用 `silentinput udp on` 重新开启。
- 可用以下命令实时观察触控板端到端速率与丢包：
  ```bash
  silentinput stats
  ```

---

## 5. USB 有线连不上

1. 确认手机已开启 **USB 调试**，并且在电脑上执行 `adb devices` 能看到你的设备状态为 **`device`**（如果是 `unauthorized`，请解锁手机屏幕点「允许 USB 调试」；如果是 `no permissions`，检查电脑端 `android-udev-rules`）。
2. 确认电脑端「设置 → 更多设置 → **USB 免密直连**」开启（默认开启）。
3. **使用非默认 ADB 端口（`ANDROID_ADB_SERVER_PORT`）**：
   `silentinput.service` 运行在 `systemd --user` 环境下，在终端里临时 `export ANDROID_ADB_SERVER_PORT=...` 不会传给后台服务。请写入持久配置并重载 systemd：
   ```bash
   mkdir -p ~/.config/environment.d
   echo 'ANDROID_ADB_SERVER_PORT=5037' > ~/.config/environment.d/adb.conf
   systemctl --user daemon-reload
   silentinput restart
   ```

---

## 6. 蓝牙连不上或被拦截

1. 确保两台设备已经在操作系统层面完成配对（且电脑蓝牙服务 `bluetooth.service` 处于运行状态）。
2. 运行 `silentinput bluetooth` 查看电脑蓝牙适配器是否处于开启与已配对状态。
3. 在手机端 **设置 → 蓝牙** 确认已授予 `BLUETOOTH_CONNECT`（附近设备）权限。
4. 检查电脑控制中心首页的「已临时屏蔽」卡片及设置页「永久屏蔽蓝牙设备」列表，确认没有误屏蔽该手机的蓝牙 MAC 地址。

---

## 7. 弹出「TLS 证书指纹变更」警告框

这说明你之前在这台设备上保存过某台主机的 TOFU 证书指纹，而现在服务器发来的证书指纹与历史记录不一致。

### 什么时候是正常的？
- 你手动删除/重置过电脑端 `~/.config/silentinput/cert.pem` 或运行过 `silentinput reset`；
- 在同一局域网 IP 上换了一台新电脑提供服务。

### 什么时候要警惕？
- 电脑端什么都没动过，但手机在陌生的公共 Wi-Fi 上连某个已知 IP 时突然报指纹变更。

**确认安全后的处理**：在手机端 **设置 → 局域网** 点开报错详情确认新指纹，点击 **「信任新证书并重连」**（或「重置指纹」）即可重新钉扎新指纹；也可以在电脑端执行 `silentinput status` 核对当前证书短指纹是否与手机弹窗里显示的「新指纹」一致。
