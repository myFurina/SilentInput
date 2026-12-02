use silentinput_core::i18n::{ltxt, LocalizedText};

macro_rules! define_messages {
    ($( $name:ident => ($zh_hans:expr, $zh_hant:expr, $en:expr, $pl:expr) ),* $(,)?) => {
        $(
            pub const $name: LocalizedText = ltxt($zh_hans, $zh_hant, $en, $pl);
        )*
        #[cfg(test)]
        pub const ALL_GUI_MESSAGES: &[(&str, LocalizedText)] = &[
            $(
                (stringify!($name), $name),
            )*
        ];
    };
}

define_messages! {
    HEADER_TITLE => (
        "SilentInput 控制中心",
        "SilentInput 控制中心",
        "SilentInput Control Center",
        "Centrum sterowania SilentInput"
    ),
    STATUS_RUNNING => ("运行中", "執行中", "Running", "Działa"),
    STATUS_STOPPED => ("已停止", "已停止", "Stopped", "Zatrzymano"),

    // Actions & Toasts
    ERR_READ_LOGS => (
        "读取日志失败",
        "讀取日誌失敗",
        "Failed to read logs",
        "Nie udało się odczytać logów"
    ),
    ERR_RESTART_FAILED => (
        "重启服务调用失败",
        "重啟服務呼叫失敗",
        "Failed to restart service",
        "Nie udało się zrestartować usługi"
    ),
    ERR_WORKER_FAILED => (
        "后台操作失败",
        "背景操作失敗",
        "Background action failed",
        "Operacja w tle nie powiodła się"
    ),
    TOAST_KEY_COPIED => (
        "配对密钥已复制",
        "配對金鑰已複製",
        "Pairing key copied",
        "Skopiowano klucz parowania"
    ),
    TOAST_NEW_KEY => (
        "已生成新密钥: {0}...",
        "已產生新金鑰: {0}...",
        "New key generated: {0}...",
        "Wygenerowano nowy klucz: {0}..."
    ),
    TOAST_EXPIRE_SET => (
        "有效期已设为: {0}",
        "有效期限已設為: {0}",
        "Expiration set to: {0}",
        "Ustawiono wygaśnięcie: {0}"
    ),
    TOAST_DISCONNECTED => (
        "已断开该连接（已通知手机停止自动重连）",
        "已中斷該連線（已通知手機停止自動重連）",
        "Disconnected (auto-reconnect stopped on device)",
        "Rozłączono (zatrzymano automatyczne łączenie)"
    ),
    TOAST_CLIENT_OFFLINE => (
        "设备已离线",
        "裝置已離線",
        "Client already disconnected",
        "Urządzenie jest już rozłączone"
    ),
    TOAST_DISCONNECTED_BLOCKED_IP => (
        "已断开并临时屏蔽 {0}，可随时在主页解除",
        "已中斷並暫時封鎖 {0}，可隨時在首頁解除",
        "Disconnected and temporarily blocked {0}",
        "Rozłączono i tymczasowo zablokowano {0}"
    ),
    TOAST_DISCONNECTED_BLOCKED_BT => (
        "已断开并临时屏蔽蓝牙设备 {0}，可随时在主页解除",
        "已中斷並暫時封鎖藍牙裝置 {0}，可隨時在首頁解除",
        "Disconnected and temporarily blocked Bluetooth device {0}",
        "Rozłączono i tymczasowo zablokowano Bluetooth {0}"
    ),
    TOAST_DISCONNECTED_ROTATED => (
        "已断开连接并更换新配对密钥（主页二维码已更新）",
        "已中斷連線並更換新配對金鑰（首頁 QR Code 已更新）",
        "Disconnected and rotated pairing key (QR updated)",
        "Rozłączono i zmieniono klucz parowania (QR zaktualizowany)"
    ),
    TOAST_ADDED_PERMANENT_BLACKLIST => (
        "已将 {0} 加入永久黑名单",
        "已將 {0} 加入永久黑名單",
        "Added {0} to permanent blacklist",
        "Dodano {0} do stałej czarnej listy"
    ),
    TOAST_ADDED_PERMANENT_BT_BLOCKLIST => (
        "已永久拉黑蓝牙设备 {0}",
        "已永久封鎖藍牙裝置 {0}",
        "Permanently blocked Bluetooth device {0}",
        "Trwale zablokowano urządzenie Bluetooth {0}"
    ),
    TOAST_REMOVED_PERMANENT_BT_BLOCKLIST => (
        "已移除蓝牙屏蔽: {0}",
        "已移除藍牙封鎖: {0}",
        "Unblocked Bluetooth device {0}",
        "Usunięto blokadę Bluetooth {0}"
    ),
    TOAST_CLEARED_BT_BLOCKLIST => (
        "已清空永久蓝牙屏蔽列表",
        "已清空永久藍牙封鎖清單",
        "Cleared permanent Bluetooth blocklist",
        "Wyczyszczono stałą listę blokad Bluetooth"
    ),
    TOAST_CLEARED_BLACKLIST => (
        "已清空永久黑名单",
        "已清空永久黑名單",
        "Cleared permanent blacklist",
        "Wyczyszczono stałą czarną listę"
    ),
    TOAST_UNBLOCKED_IP => (
        "已解除屏蔽 {0}",
        "已解除封鎖 {0}",
        "Unblocked {0}",
        "Odblokowano {0}"
    ),
    TOAST_UNBLOCKED_BT => (
        "已解除蓝牙屏蔽 {0}",
        "已解除藍牙封鎖 {0}",
        "Unblocked Bluetooth device {0}",
        "Odblokowano Bluetooth {0}"
    ),
    TOAST_UNBLOCKED_ALL => (
        "已解除全部临时屏蔽",
        "已解除全部暫時封鎖",
        "Unblocked all blocked devices",
        "Odblokowano wszystkie urządzenia"
    ),
    TOAST_URL_COPIED => (
        "已复制链接: {0}",
        "已複製連結: {0}",
        "Copied link: {0}",
        "Skopiowano link: {0}"
    ),
    TOAST_DISCONNECTED_ALL => (
        "已断开全部活跃连接",
        "已中斷全部活躍連線",
        "Disconnected all clients",
        "Rozłączono wszystkich klientów"
    ),
    TOAST_TRANSPORT_RESTARTING => (
        "已更新传输设置，正在重启服务...",
        "已更新傳輸設定，正在重啟服務...",
        "Transport setting updated, restarting service...",
        "Zaktualizowano transport, restartowanie usługi..."
    ),
    TOAST_TRANSPORT_SAVED => (
        "已保存传输设置",
        "已儲存傳輸設定",
        "Transport setting saved",
        "Zapisano ustawienia transportu"
    ),
    TOAST_TLS_RESTARTING => (
        "已更新加密设置，正在重启服务...",
        "已更新加密設定，正在重啟服務...",
        "TLS setting updated, restarting service...",
        "Zaktualizowano TLS, restartowanie usługi..."
    ),
    TOAST_IP_COPIED => (
        "已复制 IP: {0}",
        "已複製 IP: {0}",
        "Copied IP: {0}",
        "Skopiowano IP: {0}"
    ),
    TOAST_ACL_RESTARTING => (
        "控制模式已更新，正在重启服务...",
        "存取模式已更新，正在重啟服務...",
        "Access control mode updated, restarting service...",
        "Zmieniono tryb dostępu, restartowanie usługi..."
    ),
    TOAST_ACL_UPDATED => (
        "控制模式已更新",
        "存取模式已更新",
        "Access control mode updated",
        "Zaktualizowano tryb dostępu"
    ),
    TOAST_LANGUAGE_UPDATED => (
        "界面语言已切换",
        "介面語言已切換",
        "Interface language updated",
        "Zmieniono język interfejsu"
    ),
    TOAST_THEME_UPDATED => (
        "界面外观已切换",
        "介面外觀已切換",
        "Appearance theme updated",
        "Zmieniono motyw interfejsu"
    ),
    TOAST_LIGHT_PRESET => (
        "浅色配色已切换: {0}",
        "淺色配色已切換: {0}",
        "Light theme: {0}",
        "Jasny motyw: {0}"
    ),
    TOAST_DARK_PRESET => (
        "深色配色已切换: {0}",
        "深色配色已切換: {0}",
        "Dark theme: {0}",
        "Ciemny motyw: {0}"
    ),
    TOAST_RESTARTING_SERVICE => (
        "服务正在重启...",
        "服務正在重啟...",
        "Restarting service...",
        "Restartowanie usługi..."
    ),
    TOAST_SERVICE_RESTARTED => (
        "服务已重启",
        "服務已重啟",
        "Service restarted",
        "Usługa została zrestartowana"
    ),
    LOADING_LOGS => (
        "正在加载日志...",
        "正在載入日誌...",
        "Loading logs...",
        "Ładowanie logów..."
    ),
    TOAST_FACTORY_RESET => (
        "已恢复出厂默认设置，后台服务已重启",
        "已恢復出廠預設設定，背景服務已重啟",
        "Restored factory defaults and restarted daemon",
        "Przywrócono ustawienia fabryczne i zrestartowano usługę"
    ),
    TOAST_STOPPING_SERVICE => (
        "正在停止服务...",
        "正在停止服務...",
        "Stopping service...",
        "Zatrzymywanie usługi..."
    ),
    TOAST_UNINSTALLING => (
        "正在卸载...",
        "正在解除安裝...",
        "Uninstalling...",
        "Odinstalowywanie..."
    ),

    // Picker Options
    OPT_EXPIRE_NEVER => ("永不过期", "永不過期", "Never", "Nigdy"),
    OPT_EXPIRE_24H => ("24 小时", "24 小時", "24 hours", "24 godziny"),
    OPT_EXPIRE_7D => ("7 天", "7 天", "7 days", "7 dni"),
    OPT_EXPIRE_1H => ("1 小时", "1 小時", "1 hour", "1 godzina"),
    OPT_ACL_WHITELIST => ("白名单", "白名單", "Whitelist", "Biała lista"),
    OPT_ACL_BLACKLIST => ("黑名单", "黑名單", "Blacklist", "Czarna lista"),
    OPT_ACL_ALL => ("允许所有网络", "允許所有網路", "Allow all", "Zezwalaj wszystkim"),
    OPT_ACL_LOCALHOST => (
        "仅限本机 USB",
        "僅限本機 USB",
        "Localhost USB",
        "Tylko lokalne USB"
    ),
    OPT_FOLLOW_SYSTEM => ("跟随系统", "跟隨系統", "Follow System", "Systemowy"),
    OPT_THEME_LIGHT => ("浅色", "淺色", "Light", "Jasny"),
    OPT_THEME_DARK => ("深色", "深色", "Dark", "Ciemny"),

    // Home View
    HOME_SCAN_PAIR => (
        "手机端扫码即可配对",
        "手機端掃碼即可配對",
        "Scan with mobile app to pair",
        "Zeskanuj w aplikacji mobilnej"
    ),
    HOME_HIDE_KEY => ("隐藏密钥", "隱藏金鑰", "Hide Key", "Ukryj klucz"),
    HOME_SHOW_KEY => ("显示密钥", "顯示金鑰", "Show Key", "Pokaż klucz"),
    HOME_NEW_KEY => ("更换密钥", "更換金鑰", "New Key", "Nowy klucz"),
    HOME_LOCALHOST_BANNER => (
        "当前仅限本机 USB · 点此设置局域网",
        "目前僅限本機 USB · 點此設定區域網路",
        "Localhost USB only · Tap to allow LAN",
        "Tylko lokalne USB · Kliknij, aby ustawić LAN"
    ),
    HOME_COPY => ("复制", "複製", "Copy", "Kopiuj"),
    HOME_ACTIVE_CONNECTIONS => (
        "活跃连接 ({0})",
        "活躍連線 ({0})",
        "Active Connections ({0})",
        "Aktywne połączenia ({0})"
    ),
    HOME_DISCONNECT_ALL => ("全部断开", "全部中斷", "Disconnect All", "Rozłącz wszystkie"),
    TRANSPORT_BLUETOOTH => ("蓝牙", "藍牙", "Bluetooth", "Bluetooth"),
    AUTH_VERIFIED => ("已认证", "已驗證", "Verified", "Zweryfikowano"),
    AUTH_PENDING => ("认证中", "驗證中", "Pending", "Oczekuje"),
    HOME_KICK => ("断开", "中斷", "Kick", "Rozłącz"),
    HOME_BLOCKED_DEVICES => (
        "已临时屏蔽 ({0})",
        "已暫時封鎖 ({0})",
        "Temporarily Blocked ({0})",
        "Tymczasowo zablokowane ({0})"
    ),
    HOME_TAG_LAN_TEMP => (
        "LAN IP · 重启服务后失效",
        "LAN IP · 重啟服務後失效",
        "LAN IP · Clears on restart",
        "LAN IP · Znika po restarcie"
    ),
    HOME_TAG_BT_TEMP => (
        "蓝牙 · 重启服务后失效",
        "藍牙 · 重啟服務後失效",
        "Bluetooth · Clears on restart",
        "Bluetooth · Znika po restarcie"
    ),
    HOME_UNBLOCK_ALL => ("全部解除", "全部解除", "Unblock All", "Odblokuj wszystkie"),
    HOME_PERMANENT_BLOCK => ("永久屏蔽", "永久封鎖", "Permanent", "Na stałe"),
    HOME_UNBLOCK => ("解除", "解除", "Unblock", "Odblokuj"),

    // Tooltips
    TOOLTIP_LOGS => ("运行日志", "執行日誌", "Logs", "Logi"),
    TOOLTIP_HELP => ("帮助与关于", "說明與關於", "Help & About", "Pomoc i info"),
    TOOLTIP_SETTINGS => ("设置", "設定", "Settings", "Ustawienia"),
    TOOLTIP_BACK => ("返回", "返回", "Back", "Wstecz"),

    // Settings View
    SETTINGS_TITLE => ("设置", "設定", "Settings", "Ustawienia"),
    SETTINGS_ACCESS_MODE => ("访问模式", "存取模式", "Access Mode", "Tryb dostępu"),
    SETTINGS_WHITELIST_LABEL => (
        "IP 白名单 (支持 * 通配符或 CIDR)",
        "IP 白名單 (支援 * 萬用字元或 CIDR)",
        "IP Whitelist (* wildcard or CIDR)",
        "Biała lista IP (symbol * lub CIDR)"
    ),
    SETTINGS_INVALID_SUBNET => (
        "无法识别网段: {0}",
        "無法辨識網段: {0}",
        "Invalid subnet: {0}",
        "Nieprawidłowa podsieć: {0}"
    ),
    SETTINGS_BLACKLIST_LABEL => (
        "IP 黑名单 (支持 * 通配符或 CIDR)",
        "IP 黑名單 (支援 * 萬用字元或 CIDR)",
        "IP Blacklist (* wildcard or CIDR)",
        "Czarna lista IP (symbol * lub CIDR)"
    ),
    SETTINGS_PERMANENT_BLACKLIST_LABEL => (
        "永久黑名单 (优先拦截)",
        "永久黑名單 (優先攔截)",
        "Permanent Blacklist (takes precedence)",
        "Stała czarna lista (ma pierwszeństwo)"
    ),
    SETTINGS_PERMANENT_BT_BLOCKLIST => (
        "永久屏蔽蓝牙设备",
        "永久封鎖藍牙裝置",
        "Blocked Bluetooth Devices",
        "Zablokowane urządzenia Bluetooth"
    ),
    SETTINGS_CLEAR => ("清空", "清空", "Clear", "Wyczyść"),
    SETTINGS_START_AT_LOGIN => (
        "开机自动启动",
        "開機自動啟動",
        "Start at Login",
        "Uruchamiaj przy logowaniu"
    ),
    SETTINGS_SECTION_ACCESS => (
        "连接与权限",
        "連線與權限",
        "Connection & Access",
        "Połączenie i dostęp"
    ),
    SETTINGS_DARK_PRESET => ("深色配色", "深色配色", "Dark Theme", "Ciemny motyw"),
    SETTINGS_LIGHT_PRESET => ("浅色配色", "淺色配色", "Light Theme", "Jasny motyw"),
    SETTINGS_SECTION_INTERFACE => ("界面设置", "介面設定", "Interface", "Interfejs"),
    SETTINGS_LANGUAGE => ("界面语言", "介面語言", "Language", "Język"),
    SETTINGS_THEME => ("界面外观", "介面外觀", "Theme", "Wygląd"),
    SETTINGS_MORE_TITLE => ("更多设置", "更多設定", "More Settings", "Więcej ustawień"),
    SETTINGS_SECTION_SECURITY => (
        "安全与传输",
        "安全與傳輸",
        "Security & Transport",
        "Bezpieczeństwo i transport"
    ),
    SETTINGS_SECTION_CLIPBOARD_USB => (
        "剪贴板与 USB",
        "剪貼簿與 USB",
        "Clipboard & USB",
        "Schowek i USB"
    ),
    SETTINGS_SECTION_NETWORK_MAINT => (
        "网络与维护",
        "網路與維護",
        "Network & Maintenance",
        "Sieć i konserwacja"
    ),
    SETTINGS_NO_USB => (
        "当前未检测到 USB 设备",
        "目前未偵測到 USB 裝置",
        "No USB device detected",
        "Nie wykryto urządzenia USB"
    ),
    SETTINGS_USB_CONNECTED => (
        "已连接: {0}",
        "已連線: {0}",
        "Connected: {0}",
        "Połączono: {0}"
    ),
    SETTINGS_HOST_IPS => (
        "本机 IP (点击复制)",
        "本機 IP (點擊複製)",
        "Host IPs (click to copy)",
        "Adresy IP hosta (kliknij, aby skopiować)"
    ),
    SETTINGS_NO_LAN_IP => (
        "未检测到局域网 IP",
        "未偵測到區域網路 IP",
        "No LAN IP detected",
        "Nie wykryto IP w sieci LAN"
    ),
    SETTINGS_RESTART => ("重启服务", "重啟服務", "Restart", "Restartuj"),
    SETTINGS_RESET => ("恢复默认", "恢復預設", "Reset", "Resetuj"),
    SETTINGS_UNINSTALL => ("卸载", "解除安裝", "Uninstall", "Odinstaluj"),
    SETTINGS_KEY_EXPIRATION => ("密钥有效期", "金鑰有效期限", "Key Expiration", "Ważność klucza"),
    SETTINGS_USB_DIRECT => (
        "USB 免密直连",
        "USB 免密直連",
        "USB Direct Connect",
        "Połączenie USB bez klucza"
    ),
    SETTINGS_RESTORE_CLIPBOARD => (
        "粘贴后还原剪贴板",
        "貼上後還原剪貼簿",
        "Restore Clipboard After Paste",
        "Przywróć schowek po wklejeniu"
    ),
    SETTINGS_ALLOW_CLIPBOARD_READ => (
        "允许手机读取电脑剪贴板",
        "允許手機讀取電腦剪貼簿",
        "Allow Mobile Clipboard Read",
        "Zezwalaj na odczyt schowka"
    ),
    SETTINGS_TLS_WSS => (
        "TLS 传输加密 (WSS)",
        "TLS 傳輸加密 (WSS)",
        "TLS Encryption (WSS)",
        "Szyfrowanie TLS (WSS)"
    ),
    SETTINGS_UDP_MOUSE => (
        "UDP 鼠标通道",
        "UDP 滑鼠通道",
        "UDP Mouse Channel",
        "Kanał myszy UDP"
    ),
    SETTINGS_UDP_MOUSE_SUB => (
        "关闭后局域网仅使用 TCP",
        "關閉後區域網路僅使用 TCP",
        "Turn off to use TCP only on LAN",
        "Wyłącz, aby używać tylko TCP w LAN"
    ),

    // Modals
    MODAL_TLS_ON_FP => (
        "TLS 开启 · 指纹 {0}",
        "TLS 開啟 · 指紋 {0}",
        "TLS On · {0}",
        "TLS wł. · {0}"
    ),
    MODAL_TLS_ON => ("TLS 开启", "TLS 開啟", "TLS On", "TLS wł."),
    MODAL_TLS_OFF => (
        "TLS 已关闭 (明文 WS)",
        "TLS 已關閉 (明文 WS)",
        "TLS Off (Plain WS)",
        "TLS wył. (czysty WS)"
    ),
    MODAL_QR_TITLE => (
        "扫码配对手机端",
        "掃碼配對手機端",
        "Scan QR Code to Pair",
        "Zeskanuj kod QR"
    ),
    MODAL_CLOSE => ("关闭", "關閉", "Close", "Zamknij"),
    MODAL_CANCEL => ("取消", "取消", "Cancel", "Anuluj"),
    MODAL_QR_HINT => (
        "在手机端「网络设置 -> 扫码配对」扫描即可写入主机、密钥与证书指纹。",
        "在手機端「網路設定 -> 掃碼配對」掃描即可寫入主機、金鑰與憑證指紋。",
        "Scan with the mobile app under Network Settings -> Scan QR to save host, key, and TLS fingerprint.",
        "Zeskanuj w aplikacji (Ustawienia sieci -> Skanuj QR), aby zapisać hosta, klucz i odcisk TLS."
    ),
    MODAL_HOST => ("主机", "主機", "Host", "Host"),
    MODAL_ADDRESS => ("地址", "位址", "Address", "Adres"),
    MODAL_QR_LOCALHOST_WARN => (
        "提示：当前访问控制为「仅限本机」，局域网扫码连接前请先改为「白名单」。",
        "提示：目前存取控制為「僅限本機」，區域網路掃碼連線前請先改為「白名單」。",
        "Note: Access control is 'Localhost Only'. Switch to 'Whitelist' before LAN QR pairing.",
        "Uwaga: Tryb dostępu to „Tylko lokalne”. Zmień na „Biała lista” przed parowaniem w LAN."
    ),
    MODAL_HELP_TITLE => (
        "帮助与关于",
        "說明與關於",
        "Help & About",
        "Pomoc i informacje"
    ),
    HELP_ABOUT_VERSION => (
        "SilentInput 桌面端 v{0}",
        "SilentInput 桌面端 v{0}",
        "SilentInput Desktop v{0}",
        "SilentInput Desktop v{0}"
    ),
    HELP_REPO_LABEL => ("GitHub 仓库", "GitHub 儲存庫", "GitHub", "GitHub"),
    HELP_RELEASES_LABEL => ("版本发布", "版本發布", "Releases", "Wydania"),
    HELP_ISSUES_LABEL => ("问题反馈", "問題回報", "Feedback", "Zgłoś błąd"),
    MODAL_HELP_1_TITLE => (
        "🔌 1. USB 有线连接（默认免密）",
        "🔌 1. USB 有線連線（預設免密）",
        "🔌 1. USB Wired Connection",
        "🔌 1. Połączenie przewodowe USB"
    ),
    MODAL_HELP_1_BODY => (
        "• 手机开启「开发者选项」和「USB 调试」，用数据线连接电脑。\n• 手机端选择「USB 有线」即可自动通过 adb 转发连接，无需输入 IP 和密钥。",
        "• 手機開啟「開發人員選項」和「USB 偵錯」，用傳輸線連接電腦。\n• 手機端選擇「USB 有線」即可自動透過 adb 轉發連線，無需輸入 IP 和金鑰。",
        "• Enable Developer Options and USB Debugging on your phone and plug in via USB.\n• Select 'USB Wired' on the phone to connect over adb forward without IP or key.",
        "• Włącz Opcje programistyczne i Debugowanie USB w telefonie oraz podłącz kabel USB.\n• Wybierz „USB Przewodowe” w aplikacji, aby połączyć się przez adb bez IP i klucza."
    ),
    MODAL_HELP_2_TITLE => (
        "📶 2. Wi-Fi 局域网连接",
        "📶 2. Wi-Fi 區域網路連線",
        "📶 2. Wi-Fi LAN Connection",
        "📶 2. Połączenie Wi-Fi LAN"
    ),
    MODAL_HELP_2_BODY => (
        "• 确保手机与电脑在同一局域网，并将访问控制设为「白名单」。\n• 点击「扫码配对」用手机扫码，或手动输入本机 IP 与配对密钥。\n• 放行防火墙 53318/udp 可使用加密 UDP 鼠标通道（否则自动使用 TCP）。",
        "• 確保手機與電腦在同一區域網路，並將存取控制設為「白名單」。\n• 點擊「掃碼配對」用手機掃碼，或手動輸入本機 IP 與配對金鑰。\n• 放行防火牆 53318/udp 可使用加密 UDP 滑鼠通道（否則自動使用 TCP）。",
        "• Ensure phone and PC are on the same LAN and set Access Control to 'Whitelist'.\n• Click 'QR Pair' to scan from the mobile app, or enter IP and Pairing Key manually.\n• Allow 53318/udp in your firewall for encrypted UDP mouse packets (falls back to TCP).",
        "• Upewnij się, że telefon i komputer są w tej samej sieci LAN, i ustaw Tryb dostępu na „Biała lista”.\n• Zeskanuj kod QR w aplikacji lub wpisz ręcznie IP oraz klucz parowania.\n• Otwórz port 53318/udp w zaporze dla szyfrowanej myszy UDP (w przeciwnym razie użyje TCP)."
    ),
    MODAL_HELP_3_TITLE => (
        "🔵 3. 蓝牙无线连接",
        "🔵 3. 藍牙無線連線",
        "🔵 3. Bluetooth Connection",
        "🔵 3. Połączenie Bluetooth"
    ),
    MODAL_HELP_3_BODY => (
        "• 在系统蓝牙设置中配对此电脑与手机。\n• 手机端切换至「蓝牙」标签页，选择此电脑即可输入。",
        "• 在系統藍牙設定中配對此電腦與手機。\n• 手機端切換至「藍牙」分頁，選擇此電腦即可輸入。",
        "• Pair the phone and PC in system Bluetooth settings.\n• Switch to 'Bluetooth' in the mobile app and select this PC.",
        "• Sparuj telefon i komputer w systemowych ustawieniach Bluetooth.\n• Przełącz na zakładkę „Bluetooth” w aplikacji mobilnej i wybierz ten komputer."
    ),
    MODAL_HELP_4_TITLE => (
        "🛡️ 4. 访问控制与密钥",
        "🛡️ 4. 存取控制與金鑰",
        "🛡️ 4. Access Control & Keys",
        "🛡️ 4. Kontrola dostępu i klucze"
    ),
    MODAL_HELP_4_BODY => (
        "• 默认使用「仅限本机」，仅接收本机 USB 转发，不接受局域网连接。\n• 配对密钥默认每 1 小时自动轮换一次，可按需调整。\n• 白名单支持通配符（192.168.*）和 CIDR（172.16.0.0/12）。",
        "• 預設使用「僅限本機」，僅接收本機 USB 轉發，不接受區域網路連線。\n• 配對金鑰預設每 1 小時自動輪換一次，可依需求調整。\n• 白名單支援萬用字元（192.168.*）和 CIDR（172.16.0.0/12）。",
        "• Defaults to 'Localhost Only' so only local USB forwarding is accepted.\n• Pairing key rotates every 1 hour by default.\n• Whitelist supports wildcards (192.168.*) and CIDR (172.16.0.0/12).",
        "• Domyślnie tryb „Tylko lokalne” akceptuje wyłącznie przekierowanie USB.\n• Klucz parowania zmienia się automatycznie co godzinę.\n• Biała lista obsługuje symbole wieloznaczne (192.168.*) oraz CIDR (172.16.0.0/12)."
    ),
    MODAL_RESET_TITLE => (
        "确认恢复默认设置？",
        "確認恢復預設設定？",
        "Reset to Factory Defaults?",
        "Przywrócić ustawienia fabryczne?"
    ),
    MODAL_RESET_BODY => (
        "此操作将重置以下配置并重启服务：\n• 访问控制：仅限本机\n• 密钥有效期：1 小时\n• 生成新的 256 位配对密钥\n• 白名单恢复默认网段（127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12）",
        "此操作將重設以下設定並重啟服務：\n• 存取控制：僅限本機\n• 金鑰有效期限：1 小時\n• 產生新的 256 位元配對金鑰\n• 白名單恢復預設網段（127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12）",
        "This resets the following settings and restarts the service:\n• Access mode: Localhost Only\n• Key expiration: 1 hour\n• Generate a new 256-bit pairing key\n• Restore default whitelist subnets",
        "Spowoduje to zresetowanie ustawień i restart usługi:\n• Tryb dostępu: Tylko lokalne\n• Ważność klucza: 1 godzina\n• Wygenerowanie nowego 256-bitowego klucza parowania\n• Przywrócenie domyślnej białej listy podsieci"
    ),
    MODAL_RESET_CONFIRM => (
        "确认恢复",
        "確認恢復",
        "Confirm Reset",
        "Przywróć"
    ),
    MODAL_KICK_TARGET => (
        "目标设备: {0} ({1})",
        "目標裝置: {0} ({1})",
        "Target: {0} ({1})",
        "Cel: {0} ({1})"
    ),
    MODAL_KICK_DESC_LAN => (
        "• 仅断开：通知手机端停止自动重连；误点时手机上重连即可恢复。\n• 断开并屏蔽 IP：拦截该局域网 IP 重新连入，可在主页一键「解除」。\n• 断开并换密钥：立即刷新配对密钥，自己手机重扫主页二维码即可恢复。",
        "• 僅中斷：通知手機端停止自動重連；誤點時手機上重連即可恢復。\n• 中斷並封鎖 IP：攔截該區域網路 IP 重新連入，可在首頁一鍵「解除」。\n• 中斷並換金鑰：立即重新整理配對金鑰，自己手機重掃首頁 QR Code 即可恢復。",
        "• Disconnect Only: stops auto-reconnect; tap Connect on your phone to restore.\n• Block IP: blocks this LAN IP until unblocked on Home or daemon restarts.\n• Rotate Key: generates a new pairing key; scan Home QR to reconnect your phone.",
        "• Tylko rozłącz: zatrzymuje automatyczne łączenie; kliknij Połącz w telefonie, aby wrócić.\n• Zablokuj IP: blokuje ten adres LAN do czasu odblokowania lub restartu.\n• Zmień klucz: generuje nowy klucz parowania; zeskanuj kod QR, aby połączyć ponownie."
    ),
    MODAL_KICK_DESC_LOCAL => (
        "仅断开当前会话并通知手机停止自动重连；如果误点，直接在手机端点击重连即可恢复。",
        "僅中斷目前工作階段並通知手機停止自動重連；如果誤點，直接在手機端點擊重連即可恢復。",
        "Disconnects this session and stops mobile auto-reconnect. Tap Connect on your phone if done by mistake.",
        "Rozłącza bieżącą sesję i zatrzymuje automatyczne łączenie. W razie pomyłki kliknij Połącz w telefonie."
    ),
    MODAL_KICK_DESC_BT => (
        "• 仅断开：关闭当前蓝牙会话，手机侧手动重连可恢复。\n• 断开并临时屏蔽：拦截该蓝牙设备重新连入，可在主页一键「解除」或转为永久屏蔽。",
        "• 僅中斷：關閉目前藍牙工作階段，手機端手動重連可恢復。\n• 中斷並暫時封鎖：攔截該藍牙裝置重新連入，可在首頁一鍵「解除」或轉為永久封鎖。",
        "• Disconnect Only: closes the Bluetooth session; tap Connect on your phone to restore.\n• Block Bluetooth Device: rejects reconnects from this MAC until unblocked on Home.",
        "• Tylko rozłącz: zamyka sesję Bluetooth; kliknij Połącz w telefonie, aby wrócić.\n• Zablokuj Bluetooth: odrzuca ponowne połączenia z tego MAC do czasu odblokowania."
    ),
    MODAL_KICK_ONLY => ("仅断开", "僅中斷", "Disconnect Only", "Tylko rozłącz"),
    MODAL_KICK_BLOCK_IP => (
        "断开并临时屏蔽此 IP（可解除）",
        "中斷並暫時封鎖此 IP（可解除）",
        "Disconnect & Block IP (Reversible)",
        "Rozłącz i tymczasowo zablokuj IP"
    ),
    MODAL_KICK_BLOCK_BT => (
        "断开并临时屏蔽此蓝牙设备（可解除）",
        "中斷並暫時封鎖此藍牙裝置（可解除）",
        "Disconnect & Block Bluetooth Device",
        "Rozłącz i tymczasowo zablokuj Bluetooth"
    ),
    MODAL_KICK_ROTATE => (
        "断开并更换配对密钥",
        "中斷並更換配對金鑰",
        "Disconnect & Rotate Key",
        "Rozłącz i zmień klucz parowania"
    ),
    MODAL_KICK_TITLE => (
        "管理活跃连接",
        "管理活躍連線",
        "Manage Connection",
        "Zarządzaj połączeniem"
    ),
    MODAL_LOGS_TITLE => (
        "运行日志 (最近 80 行)",
        "執行日誌 (最近 80 行)",
        "Service Logs (Last 80 lines)",
        "Logi usługi (ostatnie 80 linii)"
    ),
    MODAL_REFRESH => ("刷新", "重新整理", "Refresh", "Odśwież"),
    MODAL_UNINSTALL_PKG_TITLE => (
        "通过包管理器卸载",
        "透過套件管理員解除安裝",
        "Uninstall via Package Manager",
        "Odinstaluj przez menedżer pakietów"
    ),
    MODAL_UNINSTALL_PKG_BODY => (
        "SilentInput 当前由系统包管理器安装。\n可在终端运行以下命令完整卸载：\n\n{0}",
        "SilentInput 目前由系統套件管理員安裝。\n可在終端機執行以下命令完整解除安裝：\n\n{0}",
        "SilentInput was installed via your system package manager.\nRun the command below in a terminal to uninstall:\n\n{0}",
        "SilentInput został zainstalowany przez menedżer pakietów.\nUruchom poniższe polecenie w terminalu, aby odinstalować:\n\n{0}"
    ),
    MODAL_STOP_AND_QUIT => (
        "仅停止服务并退出",
        "僅停止服務並退出",
        "Stop Service & Quit",
        "Zatrzymaj usługę i wyjdź"
    ),
    MODAL_UNINSTALL_USER_TITLE => (
        "确认卸载 SilentInput？",
        "確認解除安裝 SilentInput？",
        "Uninstall SilentInput?",
        "Odinstalować SilentInput?"
    ),
    MODAL_UNINSTALL_USER_BODY => (
        "这将停止正在运行的服务，并移除启动脚本与桌面图标。",
        "這將停止正在執行的服務，並移除啟動腳本與桌面圖示。",
        "This will stop the running daemon and remove startup scripts and desktop shortcuts.",
        "Spowoduje to zatrzymanie usługi oraz usunięcie skryptów autostartu i skrótów."
    ),
    MODAL_UNINSTALL_CONFIRM => ("确认卸载", "確認解除安裝", "Uninstall", "Odinstaluj"),
}
