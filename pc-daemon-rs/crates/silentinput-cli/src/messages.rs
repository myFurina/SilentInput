use silentinput_core::i18n::{ltxt, LocalizedText};

macro_rules! define_cli_messages {
    ($( $name:ident => ($zh_hans:expr, $zh_hant:expr, $en:expr, $pl:expr) ),* $(,)?) => {
        $(
            pub const $name: LocalizedText = ltxt($zh_hans, $zh_hant, $en, $pl);
        )*
        #[cfg(test)]
        pub const ALL_CLI_MESSAGES: &[(&str, LocalizedText)] = &[
            $(
                (stringify!($name), $name),
            )*
        ];
    };
}

define_cli_messages! {
    // Subcommand / Help descriptions
    HELP_HEADER => (
        "SilentInput 管理命令:",
        "SilentInput 管理命令:",
        "SilentInput Management Commands:",
        "Polecenia zarządzania SilentInput:"
    ),
    CMD_START_DESC => (
        "启动后台输入接收服务",
        "啟動背景輸入接收服務",
        "Start the background input receiver daemon",
        "Uruchom usługę odbioru danych w tle"
    ),
    CMD_STOP_DESC => (
        "停止后台服务",
        "停止背景服務",
        "Stop the background daemon",
        "Zatrzymaj usługę w tle"
    ),
    CMD_RESTART_DESC => (
        "重启后台服务",
        "重啟背景服務",
        "Restart the background daemon",
        "Zrestartuj usługę w tle"
    ),
    CMD_STATUS_DESC => (
        "查看运行状态、IP、端口、活跃连接及配对密钥",
        "檢視執行狀態、IP、連接埠、活躍連線及配對金鑰",
        "Show status, host IPs, port, clients, and pairing key",
        "Pokaż status, IP, port, aktywnych klientów i klucz parowania"
    ),
    CMD_STATS_DESC => (
        "查看触控板实时延迟、抖动与卡顿统计 (--record / --replay)",
        "檢視觸控板即時延遲、抖動與卡頓統計 (--record / --replay)",
        "Show touchpad latency, jitter, and stutter stats (--record / --replay)",
        "Pokaż statystyki opóźnień i drgań touchpada (--record / --replay)"
    ),
    CMD_KICK_DESC => (
        "断开指定的活跃客户端连接",
        "中斷指定的活躍用戶端連線",
        "Disconnect an active client connection (id or all)",
        "Rozłącz wybranego klienta (ID lub all)"
    ),
    CMD_BLOCK_DESC => (
        "屏蔽局域网 IP (-p 写入永久黑名单)",
        "封鎖區域網路 IP (-p 寫入永久黑名單)",
        "Block a LAN IP (-p adds to permanent blacklist)",
        "Zablokuj adres IP w LAN (-p dodaje do stałej czarnej listy)"
    ),
    CMD_UNBLOCK_DESC => (
        "解除 IP 屏蔽 (-p 从永久黑名单移除)",
        "解除 IP 封鎖 (-p 從永久黑名單移除)",
        "Unblock an IP (-p removes from permanent blacklist)",
        "Odblokuj adres IP (-p usuwa ze stałej czarnej listy)"
    ),
    CMD_BT_DESC => (
        "查看电脑蓝牙名称、MAC 地址及配对指引",
        "檢視電腦藍牙名稱、MAC 位址及配對指引",
        "Show PC Bluetooth name, MAC address, and pairing guide",
        "Pokaż nazwę Bluetooth komputera, adres MAC i instrukcję parowania"
    ),
    CMD_QR_DESC => (
        "在终端显示手机扫码配对二维码",
        "在終端機顯示手機掃碼配對 QR Code",
        "Render the pairing QR code in the terminal",
        "Wyświetl kod QR parowania w terminalu"
    ),
    CMD_TOKEN_DESC => (
        "查看当前配对密钥 (--reset 重新生成, --qr 显示二维码)",
        "檢視目前配對金鑰 (--reset 重新產生, --qr 顯示 QR Code)",
        "Inspect or rotate the pairing key (--reset, --expire, --qr)",
        "Sprawdź lub zmień klucz parowania (--reset, --expire, --qr)"
    ),
    CMD_TLS_DESC => (
        "查看或切换 TLS 加密 (on/off)",
        "檢視或切換 TLS 加密 (on/off)",
        "View or toggle TLS encryption (on/off)",
        "Sprawdź lub przełącz szyfrowanie TLS (on/off)"
    ),
    CMD_UDP_DESC => (
        "查看或切换 UDP 鼠标通道 (on/off，关闭仅走 TCP)",
        "檢視或切換 UDP 滑鼠通道 (on/off，關閉僅走 TCP)",
        "View or toggle the UDP mouse channel (on/off; TCP only when off)",
        "Sprawdź lub przełącz kanał myszy UDP (on/off; tylko TCP po wyłączeniu)"
    ),
    CMD_AUTOSTART_DESC => (
        "查看或切换开机自动启动 (on/off)",
        "檢視或切換開機自動啟動 (on/off)",
        "View or toggle launch at login (on/off)",
        "Sprawdź lub przełącz autostart przy logowaniu (on/off)"
    ),
    CMD_RESET_DESC => (
        "恢复默认配置并重启服务",
        "恢復預設設定並重啟服務",
        "Restore factory default config and restart service",
        "Przywróć ustawienia fabryczne i zrestartuj usługę"
    ),
    CMD_LOGS_DESC => (
        "实时跟踪后台服务运行日志",
        "即時追蹤背景服務執行日誌",
        "Follow live daemon service logs",
        "Śledź logi usługi w czasie rzeczywistym"
    ),
    CMD_GUI_DESC => (
        "打开桌面控制中心界面",
        "開啟桌面控制中心介面",
        "Launch the desktop Control Center GUI",
        "Uruchom graficzne Centrum sterowania"
    ),
    CMD_INSTALL_DESC => (
        "安装到系统 (开机自启、桌面图标、CLI 命令)",
        "安裝到系統 (開機自啟、桌面圖示、CLI 命令)",
        "Install desktop integration (autostart, icons, CLI)",
        "Zainstaluj integrację z systemem (autostart, ikony, CLI)"
    ),
    CMD_UNINSTALL_DESC => (
        "从系统中完全卸载并清理",
        "從系統中完全解除安裝並清理",
        "Uninstall SilentInput and clean up files",
        "Odinstaluj SilentInput i usuń pliki"
    ),
    CMD_VERSION_DESC => (
        "查看版本信息",
        "檢視版本資訊",
        "Show version information",
        "Pokaż informacje o wersji"
    ),
    CMD_HELP_DESC => (
        "显示帮助信息",
        "顯示說明資訊",
        "Show help information",
        "Pokaż pomoc"
    ),

    // Kick / Block / Unblock (main.rs)
    ERR_DAEMON_UNREACHABLE => (
        "❌ 无法连接后台服务控制通道，请确认服务是否运行中",
        "❌ 無法連線背景服務控制通道，請確認服務是否執行中",
        "❌ Cannot reach daemon control socket; make sure the service is running",
        "❌ Brak połączenia z gniazdem sterującym usługi; sprawdź, czy działa"
    ),
    KICK_ALL_OK => (
        "✅ 已断开 {0} 个活跃连接",
        "✅ 已中斷 {0} 個活躍連線",
        "✅ Disconnected {0} active client(s)",
        "✅ Rozłączono aktywnych klientów: {0}"
    ),
    KICK_ONE_OK => (
        "✅ 已断开连接 #{0}",
        "✅ 已中斷連線 #{0}",
        "✅ Disconnected client #{0}",
        "✅ Rozłączono klienta #{0}"
    ),
    KICK_NOT_FOUND => (
        "⚠️ 未找到连接 #{0}",
        "⚠️ 找不到連線 #{0}",
        "⚠️ Client #{0} not found",
        "⚠️ Nie znaleziono klienta #{0}"
    ),
    KICK_INVALID_TARGET => (
        "❌ 无效目标 '{0}'，请传入连接 ID 或 all",
        "❌ 無效目標 '{0}'，請傳入連線 ID 或 all",
        "❌ Invalid target '{0}'; pass a numeric client ID or 'all'",
        "❌ Nieprawidłowy cel '{0}'; podaj ID klienta lub 'all'"
    ),
    ERR_SAVE_BLACKLIST => (
        "❌ 保存永久黑名单失败: {0}",
        "❌ 儲存永久黑名單失敗: {0}",
        "❌ Failed to save permanent blacklist: {0}",
        "❌ Nie udało się zapisać stałej czarnej listy: {0}"
    ),
    ERR_SAVE_CONFIG => (
        "❌ 保存配置失败: {0}",
        "❌ 儲存設定失敗: {0}",
        "❌ Failed to save config: {0}",
        "❌ Nie udało się zapisać konfiguracji: {0}"
    ),
    BLOCK_PERM_ADDED => (
        "✅ 已将 {0} 加入永久黑名单 (断开 {1} 个活跃连接)",
        "✅ 已將 {0} 加入永久黑名單 (中斷 {1} 個活躍連線)",
        "✅ Added {0} to permanent blacklist (kicked {1} active client(s))",
        "✅ Dodano {0} do stałej czarnej listy (rozłączono klientów: {1})"
    ),
    BLOCK_PERM_EXISTS => (
        "ℹ️ {0} 已在永久黑名单中 (断开 {1} 个活跃连接)",
        "ℹ️ {0} 已在永久黑名單中 (中斷 {1} 個活躍連線)",
        "ℹ️ {0} is already in the permanent blacklist (kicked {1} active client(s))",
        "ℹ️ {0} znajduje się już na stałej czarnej liście (rozłączono klientów: {1})"
    ),
    BLOCK_PERM_ERR => (
        "❌ 加入永久黑名单失败: {0}",
        "❌ 加入永久黑名單失敗: {0}",
        "❌ Failed to add to permanent blacklist: {0}",
        "❌ Nie udało się dodać do stałej czarnej listy: {0}"
    ),
    BLOCK_TEMP_OK => (
        "✅ 已临时屏蔽 IP: {0} (同步断开 {1} 个连接；运行 silentinput unblock {2} 可恢复)",
        "✅ 已暫時封鎖 IP: {0} (同步中斷 {1} 個連線；執行 silentinput unblock {2} 可恢復)",
        "✅ Temporarily blocked IP: {0} (kicked {1} client(s); run 'silentinput unblock {2}' to restore)",
        "✅ Tymczasowo zablokowano IP: {0} (rozłączono: {1}; użyj 'silentinput unblock {2}', aby odblokować)"
    ),
    BLOCK_TEMP_ERR => (
        "❌ 屏蔽失败: {0}",
        "❌ 封鎖失敗: {0}",
        "❌ Failed to block IP: {0}",
        "❌ Nie udało się zablokować IP: {0}"
    ),
    UNBLOCK_PERM_CLEARED => (
        "✅ 已清空永久黑名单 ({0} 条，同时解除 {1} 个临时屏蔽)",
        "✅ 已清空永久黑名單 ({0} 筆，同時解除 {1} 個暫時封鎖)",
        "✅ Cleared permanent blacklist ({0} entries, also lifted {1} temporary blocks)",
        "✅ Wyczyszczono stałą czarną listę ({0} wpisów, zniesiono {1} blokad tymczasowych)"
    ),
    UNBLOCK_PERM_ONE_OK => (
        "✅ 已从永久黑名单移除: {0}",
        "✅ 已從永久黑名單移除: {0}",
        "✅ Removed from permanent blacklist: {0}",
        "✅ Usunięto ze stałej czarnej listy: {0}"
    ),
    UNBLOCK_PERM_NOT_FOUND => (
        "ℹ️ IP {0} 不在永久黑名单中",
        "ℹ️ IP {0} 不在永久黑名單中",
        "ℹ️ IP {0} is not in the permanent blacklist",
        "ℹ️ IP {0} nie znajduje się na stałej czarnej liście"
    ),
    UNBLOCK_TEMP_ALL_OK => (
        "✅ 已解除全部 {0} 个临时屏蔽 IP",
        "✅ 已解除全部 {0} 個暫時封鎖 IP",
        "✅ Unblocked all {0} temporarily blocked IP(s)",
        "✅ Odblokowano wszystkie tymczasowo zablokowane IP ({0})"
    ),
    UNBLOCK_TEMP_ONE_OK => (
        "✅ 已解除对 {0} 的临时屏蔽",
        "✅ 已解除對 {0} 的暫時封鎖",
        "✅ Unblocked temporary block for {0}",
        "✅ Usunięto tymczasową blokadę dla {0}"
    ),
    UNBLOCK_TEMP_NOT_LISTED => (
        "ℹ️ IP {0} 当前未在临时屏蔽列表中",
        "ℹ️ IP {0} 目前未在暫時封鎖列表中",
        "ℹ️ IP {0} is not currently temporarily blocked",
        "ℹ️ IP {0} nie jest obecnie tymczasowo zablokowane"
    ),
    UNBLOCK_STILL_PERMANENT => (
        "ℹ️ {0} 仍在永久黑名单中，如需移除请运行: silentinput unblock {1} --permanent",
        "ℹ️ {0} 仍在永久黑名單中，如需移除請執行: silentinput unblock {1} --permanent",
        "ℹ️ {0} is still in the permanent blacklist; remove with: silentinput unblock {1} --permanent",
        "ℹ️ {0} nadal widnieje na stałej czarnej liście; usuń przez: silentinput unblock {1} --permanent"
    ),
    UNBLOCK_IN_PERMANENT => (
        "ℹ️ {0} 在永久黑名单中，如需移除请运行: silentinput unblock {1} --permanent",
        "ℹ️ {0} 在永久黑名單中，如需移除請執行: silentinput unblock {1} --permanent",
        "ℹ️ {0} is in the permanent blacklist; remove with: silentinput unblock {1} --permanent",
        "ℹ️ {0} znajduje się na stałej czarnej liście; usuń przez: silentinput unblock {1} --permanent"
    ),

    // Status command (commands.rs)
    STATUS_BANNER => (
        "SilentInput PC Companion",
        "SilentInput PC 伴侶服務",
        "SilentInput PC Companion",
        "SilentInput Usługa PC"
    ),
    STATUS_LABEL_SERVICE => (" 服务状态:    ", " 服務狀態:    ", " Service:     ", " Usługa:      "),
    STATUS_RUNNING => ("🟢 运行中", "🟢 執行中", "🟢 Running", "🟢 Działa"),
    STATUS_STOPPED => ("⚪ 已停止", "⚪ 已停止", "⚪ Stopped", "⚪ Zatrzymana"),
    STATUS_LABEL_PORT => (" 监听端口:    ", " 監聽連接埠:  ", " Listen Port: ", " Port:        "),
    STATUS_LABEL_ACL => (" 访问控制:    ", " 存取控制:    ", " Access Mode: ", " Tryb dostępu:"),
    ACL_WHITELIST_DESC => (
        "白名单模式 (仅允许名单内 IP)",
        "白名單模式 (僅允許名單內 IP)",
        "Whitelist (only listed IPs allowed)",
        "Biała lista (tylko dozwolone IP)"
    ),
    ACL_BLACKLIST_DESC => (
        "黑名单模式 (拒绝名单内 IP，其余允许)",
        "黑名單模式 (拒絕名單內 IP，其餘允許)",
        "Blacklist (deny listed IPs, allow others)",
        "Czarna lista (blokuj wybrane IP)"
    ),
    ACL_ALL_DESC => (
        "允许所有网络 (0.0.0.0)",
        "允許所有網路 (0.0.0.0)",
        "Allow all networks (0.0.0.0)",
        "Zezwalaj wszystkim sieciom (0.0.0.0)"
    ),
    ACL_LOCALHOST_DESC => (
        "仅本机 USB (127.0.0.1)",
        "僅本機 USB (127.0.0.1)",
        "Localhost USB only (127.0.0.1)",
        "Tylko lokalne USB (127.0.0.1)"
    ),
    STATUS_LABEL_WHITELIST => (" IP 白名单:   ", " IP 白名單:   ", " Whitelist:   ", " Biała lista: "),
    STATUS_WHITELIST_EMPTY => (
        "空 (拒绝所有非本机 IP)",
        "空 (拒絕所有非本機 IP)",
        "Empty (reject all non-localhost IPs)",
        "Pusta (odrzuca połączenia spoza localhost)"
    ),
    STATUS_LABEL_BLACKLIST => (" IP 黑名单:   ", " IP 黑名單:   ", " Blacklist:   ", " Czarna lista:"),
    STATUS_EMPTY => ("空", "空", "Empty", "Pusta"),
    STATUS_LAN_IP_NONE => (
        " 电脑 IP (局域网): 未检测到有效 IP",
        " 電腦 IP (區域網路): 未偵測到有效 IP",
        " Host LAN IPs: None detected",
        " Adresy IP LAN: Brak wykrytych adresów"
    ),
    STATUS_LAN_IP_HEADER => (
        " 电脑 IP (局域网):",
        " 電腦 IP (區域網路):",
        " Host LAN IPs:",
        " Adresy IP LAN:"
    ),
    STATUS_USB_NONE => (
        " USB 有线:    未检测到连接设备",
        " USB 有線:    未偵測到連線裝置",
        " USB Wired:   No connected devices",
        " USB Przewód: Brak podłączonych urządzeń"
    ),
    STATUS_USB_CONNECTED => (
        " USB 有线:    🔌 已连接设备 ({0})",
        " USB 有線:    🔌 已連線裝置 ({0})",
        " USB Wired:   🔌 Connected ({0})",
        " USB Przewód: 🔌 Połączono ({0})"
    ),
    STATUS_LABEL_KEY => (" 配对密钥:    🔑 ", " 配對金鑰:    🔑 ", " Pairing Key: 🔑 ", " Klucz pary:  🔑 "),
    STATUS_LABEL_EXPIRE => (" 密钥有效期:  ", " 金鑰效期:    ", " Key Expiry:  ", " Ważność:     "),
    STATUS_WIRELESS_AUTH => (
        " 无线验证:    需输入配对密钥",
        " 無線驗證:    需輸入配對金鑰",
        " LAN Auth:    Pairing key required",
        " Uwierzyt.:   Wymagany klucz parowania"
    ),
    STATUS_LABEL_TLS => (" 流量加密:    ", " 流量加密:    ", " Encryption:  ", " Szyfrowanie: "),
    STATUS_TLS_ON => ("🔒 TLS 开启 (WSS)", "🔒 TLS 開啟 (WSS)", "🔒 TLS On (WSS)", "🔒 TLS wł. (WSS)"),
    STATUS_TLS_OFF => ("WS 明文", "WS 明文", "Plain WS", "Czysty WS"),
    STATUS_LABEL_UDP => (" UDP 通道:    ", " UDP 通道:    ", " UDP Channel: ", " Kanał UDP:   "),
    STATUS_UDP_ON => (
        "开启 (局域网鼠标优先 UDP)",
        "開啟 (區域網路滑鼠優先 UDP)",
        "Enabled (prefer UDP for LAN mouse)",
        "Włączony (preferuj UDP dla myszy)"
    ),
    STATUS_UDP_OFF => ("关闭 (仅 TCP)", "關閉 (僅 TCP)", "Disabled (TCP only)", "Wyłączony (tylko TCP)"),
    STATUS_USB_MODE => (
        " USB 模式:    物理线连接免密",
        " USB 模式:    實體線連線免密",
        " USB Auth:    Passwordless over USB cable",
        " Tryb USB:    Bez hasła przez kabel USB"
    ),
    STATUS_LABEL_CLIP_RESTORE => (" 剪贴板还原:  ", " 剪貼簿還原:  ", " Restore Clip:", " Przywr. sch.:"),
    STATUS_CLIP_RESTORE_ON => (
        "🟢 已开启 (文本粘贴后自动还原原剪贴板)",
        "🟢 已開啟 (文字貼上後自動還原原剪貼簿)",
        "🟢 Enabled (restores clipboard after paste)",
        "🟢 Włączone (przywraca schowek po wklejeniu)"
    ),
    STATUS_CLIP_RESTORE_OFF => ("⚪ 已关闭", "⚪ 已關閉", "⚪ Disabled", "⚪ Wyłączone"),
    STATUS_LABEL_CLIP_PULL => (" 剪贴板分享:  ", " 剪貼簿分享:  ", " Clip Share:  ", " Udost. sch.: "),
    STATUS_CLIP_PULL_ON => (
        "🟢 允许手机读取电脑剪贴板",
        "🟢 允許手機讀取電腦剪貼簿",
        "🟢 Allow mobile to read PC clipboard",
        "🟢 Zezwalaj telefonowi na odczyt schowka"
    ),
    STATUS_CLIP_PULL_OFF => ("⚪ 已禁止", "⚪ 已禁止", "⚪ Disabled", "⚪ Wyłączone"),
    STATUS_BT_CHANNEL => (
        " 蓝牙信道:    📶 RFCOMM Channel 1 (SPP 串口)",
        " 藍牙通道:    📶 RFCOMM Channel 1 (SPP 序列埠)",
        " Bluetooth:   📶 RFCOMM Channel 1 (SPP)",
        " Bluetooth:   📶 RFCOMM kanał 1 (SPP)"
    ),
    STATUS_CLIENTS_NONE => (
        " 活跃连接:    当前无设备接入",
        " 活躍連線:    目前無裝置接入",
        " Clients:     No active connections",
        " Klienci:     Brak aktywnych połączeń"
    ),
    STATUS_CLIENTS_COUNT => (
        " 活跃连接:    {0} 台设备在线 (silentinput kick <ID|all> 可断开)",
        " 活躍連線:    {0} 台裝置線上 (silentinput kick <ID|all> 可中斷)",
        " Clients:     {0} online (silentinput kick <ID|all>)",
        " Klienci:     {0} online (silentinput kick <ID|all>)"
    ),
    TRANSPORT_BLUETOOTH => ("蓝牙", "藍牙", "Bluetooth", "Bluetooth"),
    AUTH_VERIFIED => ("已认证", "已驗證", "Verified", "Zweryfikowano"),
    AUTH_PENDING => ("认证中", "驗證中", "Pending", "Oczekuje"),
    STATUS_CLIENT_ROW => (
        "   • #{0} [{1}] {2} · {3} · 已连 {4}",
        "   • #{0} [{1}] {2} · {3} · 已連 {4}",
        "   • #{0} [{1}] {2} · {3} · {4}",
        "   • #{0} [{1}] {2} · {3} · {4}"
    ),
    STATUS_TEMP_BLOCKED => (
        " 临时屏蔽:    {0} (silentinput unblock <IP|all> 可恢复)",
        " 暫時封鎖:    {0} (silentinput unblock <IP|all> 可恢復)",
        " Temp Blocks: {0} (silentinput unblock <IP|all>)",
        " Blokady IP:  {0} (silentinput unblock <IP|all>)"
    ),
    STATUS_LABEL_AUTOSTART => (" 开机自启:    ", " 開機自啟:    ", " Autostart:   ", " Autostart:   "),
    STATUS_AUTOSTART_ON => ("🟢 已开启", "🟢 已開啟", "🟢 Enabled", "🟢 Włączony"),
    STATUS_AUTOSTART_OFF => ("⚪ 已关闭", "⚪ 已關閉", "⚪ Disabled", "⚪ Wyłączony"),

    // QR command
    QR_TITLE => (
        "         SilentInput 扫码配对",
        "         SilentInput 掃碼配對",
        "        SilentInput QR Pairing",
        "      Parowanie QR SilentInput"
    ),
    QR_HOST_NAME => (" 主机名称:    ", " 主機名稱:    ", " Host Name:   ", " Nazwa hosta: "),
    QR_LAN_IP => (" 局域网 IP:   ", " 區域網路 IP: ", " LAN IPs:     ", " Adresy LAN:  "),
    QR_NO_LAN_IP => (
        "(未检测到非回环 IP，请确认网络连接)",
        "(未偵測到非迴環 IP，請確認網路連線)",
        "(No non-loopback IP detected; check network)",
        "(Brak adresu spoza localhost; sprawdź sieć)"
    ),
    QR_CERT_PENDING => ("待生成", "待產生", "Pending", "Oczekujący"),
    QR_TLS_ON => (" 传输加密:    TLS 开启 ({0})", " 傳輸加密:    TLS 開啟 ({0})", " Encryption:  TLS On ({0})", " Szyfrowanie: TLS wł. ({0})"),
    QR_TLS_OFF => (
        " 传输加密:    TLS 已关闭 (明文 WS)",
        " 傳輸加密:    TLS 已關閉 (明文 WS)",
        " Encryption:  TLS Off (Plain WS)",
        " Szyfrowanie: TLS wył. (czysty WS)"
    ),
    QR_LOCALHOST_WARN => (
        " ⚠️ 当前访问控制为「仅限本机」，手机局域网扫码前需先切换为「白名单」模式并重启服务 (silentinput restart)。",
        " ⚠️ 目前存取控制為「僅限本機」，手機區域網路掃碼前需先切換為「白名單」模式並重啟服務 (silentinput restart)。",
        " ⚠️ Access mode is 'Localhost Only'. Switch to 'Whitelist' and run 'silentinput restart' before LAN QR pairing.",
        " ⚠️ Tryb dostępu to „Tylko lokalne”. Zmień na „Biała lista” i wykonaj „silentinput restart” przed parowaniem w LAN."
    ),
    QR_RENDER_ERR => ("生成二维码失败", "產生 QR Code 失敗", "Failed to render QR code", "Nie udało się wygenerować kodu QR"),
    QR_SCAN_HINT => (
        "请使用手机 App「网络设置 -> 扫码配对」扫描上方二维码。",
        "請使用手機 App「網路設定 -> 掃碼配對」掃描上方 QR Code。",
        "Scan the QR code above in the mobile app under Network Settings -> Scan QR.",
        "Zeskanuj powyższy kod QR w aplikacji mobilnej (Ustawienia sieci -> Skanuj QR)."
    ),

    // Token command
    TOKEN_GENERATED => (
        "✅ 已生成新配对密钥: {0}",
        "✅ 已產生新配對金鑰: {0}",
        "✅ New pairing key generated: {0}",
        "✅ Wygenerowano nowy klucz parowania: {0}"
    ),
    TOKEN_RESTART_HINT => (
        "提示：如果后台服务正在运行，请执行 'silentinput restart' 使新密钥生效。",
        "提示：如果背景服務正在執行，請執行 'silentinput restart' 使新金鑰生效。",
        "Tip: If the daemon is running, run 'silentinput restart' to apply the new key.",
        "Wskazówka: Jeśli usługa działa, uruchom 'silentinput restart', aby zastosować nowy klucz."
    ),
    TOKEN_EXPIRE_INVALID => (
        "❌ 无效的有效期模式。可选值: never (不过期), 24h (24小时), 7d (7天), 1h (1小时)",
        "❌ 無效的有效期限模式。可選值: never (不過期), 24h (24小時), 7d (7天), 1h (1小時)",
        "❌ Invalid expiration mode. Valid values: never, 24h, 7d, 1h",
        "❌ Nieprawidłowy tryb wygaśnięcia. Dozwolone: never, 24h, 7d, 1h"
    ),
    TOKEN_EXPIRE_SET => (
        "✅ 已设置密钥有效期: {0}",
        "✅ 已設定金鑰有效期限: {0}",
        "✅ Key expiration set to: {0}",
        "✅ Ustawiono ważność klucza: {0}"
    ),
    TOKEN_CURRENT => (" 当前配对密钥: 🔑 ", " 目前配對金鑰: 🔑 ", " Pairing Key:  🔑 ", " Klucz pary:   🔑 "),
    TOKEN_EXPIRY => (" 密钥有效期:   ", " 金鑰效期:     ", " Key Expiry:   ", " Ważność:      "),
    TOKEN_OPTIONS_HEADER => ("常用管理选项:", "常用管理選項:", "Common options:", "Częste opcje:"),
    TOKEN_OPT_RESET => ("生成新配对密钥", "產生新配對金鑰", "Generate a new pairing key", "Wygeneruj nowy klucz parowania"),
    TOKEN_OPT_QR => ("显示配对二维码", "顯示配對 QR Code", "Show pairing QR code", "Pokaż kod QR parowania"),
    TOKEN_OPT_NEVER => ("设置为永不过期", "設定為永不過期", "Set key to never expire", "Ustaw brak wygaśnięcia"),
    TOKEN_OPT_24H => ("设置为 24 小时轮换", "設定為 24 小時輪換", "Rotate key every 24 hours", "Rotuj klucz co 24 godziny"),
    TOKEN_OPT_7D => ("设置为 7 天轮换", "設定為 7 天輪換", "Rotate key every 7 days", "Rotuj klucz co 7 dni"),
    TOKEN_OPT_1H => ("设置为 1 小时有效", "設定為 1 小時有效", "Expire key after 1 hour", "Wygasa po 1 godzinie"),

    // TLS / UDP / Autostart commands
    TLS_CURRENT_ON => (
        "🟢 已开启 (WSS，手机端需同步开启)",
        "🟢 已開啟 (WSS，手機端需同步開啟)",
        "🟢 Enabled (WSS; enable TLS on mobile too)",
        "🟢 Włączone (WSS; włącz TLS także w telefonie)"
    ),
    TLS_CURRENT_OFF => (
        "⚪ 已关闭 (WS，手机端需同步关闭)",
        "⚪ 已關閉 (WS，手機端需同步關閉)",
        "⚪ Disabled (WS; disable TLS on mobile too)",
        "⚪ Wyłączone (WS; wyłącz TLS także w telefonie)"
    ),
    TLS_STATUS_PREFIX => ("当前 TLS 加密: {0}", "目前 TLS 加密: {0}", "Current TLS setting: {0}", "Obecne szyfrowanie TLS: {0}"),
    USAGE_HEADER => ("用法:", "用法:", "Usage:", "Użycie:"),
    TLS_USAGE_ON => ("启用 TLS 加密 (默认)", "啟用 TLS 加密 (預設)", "Enable TLS encryption (default)", "Włącz szyfrowanie TLS (domyślnie)"),
    TLS_USAGE_OFF => ("停用 TLS 加密 (明文)", "停用 TLS 加密 (明文)", "Disable TLS encryption (plain WS)", "Wyłącz szyfrowanie TLS (czysty WS)"),
    TLS_NOTE => (
        "\n注: 手机端与电脑端需保持相同的加密设置。",
        "\n註: 手機端與電腦端需保持相同的加密設定。",
        "\nNote: Mobile and PC must use matching TLS settings.",
        "\nUwaga: Telefon i komputer muszą mieć zgodne ustawienia TLS."
    ),
    TLS_ENABLED_MSG => (
        "✅ 已开启 TLS 加密 (WSS)。正在重启服务...",
        "✅ 已開啟 TLS 加密 (WSS)。正在重啟服務...",
        "✅ Enabled TLS encryption (WSS). Restarting service...",
        "✅ Włączono szyfrowanie TLS (WSS). Restartowanie usługi..."
    ),
    TLS_DISABLED_MSG => (
        "⚠️ 已关闭 TLS 加密 (WS)。正在重启服务...",
        "⚠️ 已關閉 TLS 加密 (WS)。正在重啟服務...",
        "⚠️ Disabled TLS encryption (WS). Restarting service...",
        "⚠️ Wyłączono szyfrowanie TLS (WS). Restartowanie usługi..."
    ),
    ERR_UNKNOWN_ON_OFF => (
        "❌ 未知参数: {0}。请使用 on 或 off。",
        "❌ 未知參數: {0}。請使用 on 或 off。",
        "❌ Unknown argument '{0}'; use 'on' or 'off'.",
        "❌ Nieznany argument '{0}'; użyj 'on' lub 'off'."
    ),
    UDP_STATUS_PREFIX => ("当前 UDP 通道: {0}", "目前 UDP 通道: {0}", "Current UDP channel: {0}", "Obecny kanał UDP: {0}"),
    UDP_USAGE_ON => (
        "开启 UDP 鼠标通道 (默认)",
        "開啟 UDP 滑鼠通道 (預設)",
        "Enable UDP mouse channel (default)",
        "Włącz kanał myszy UDP (domyślnie)"
    ),
    UDP_USAGE_OFF => (
        "关闭 UDP 通道，局域网仅使用 TCP",
        "關閉 UDP 通道，區域網路僅使用 TCP",
        "Disable UDP channel (TCP only on LAN)",
        "Wyłącz kanał UDP (tylko TCP w LAN)"
    ),
    UDP_ENABLED_MSG => (
        "✅ 已开启 UDP 鼠标通道。正在重启服务...",
        "✅ 已開啟 UDP 滑鼠通道。正在重啟服務...",
        "✅ Enabled UDP mouse channel. Restarting service...",
        "✅ Włączono kanał myszy UDP. Restartowanie usługi..."
    ),
    UDP_DISABLED_MSG => (
        "✅ 已关闭 UDP 鼠标通道 (仅 TCP)。正在重启服务...",
        "✅ 已關閉 UDP 滑鼠通道 (僅 TCP)。正在重啟服務...",
        "✅ Disabled UDP mouse channel (TCP only). Restarting service...",
        "✅ Wyłączono kanał myszy UDP (tylko TCP). Restartowanie usługi..."
    ),
    AUTOSTART_ON_DESC => (
        "🟢 已启用 (登录桌面时自动启动)",
        "🟢 已啟用 (登入桌面時自動啟動)",
        "🟢 Enabled (starts on desktop login)",
        "🟢 Włączony (uruchamia się przy logowaniu)"
    ),
    AUTOSTART_OFF_DESC => (
        "⚪ 已关闭 (仅手动启动)",
        "⚪ 已關閉 (僅手動啟動)",
        "⚪ Disabled (manual start only)",
        "⚪ Wyłączony (tylko ręczne uruchamianie)"
    ),
    AUTOSTART_STATUS_PREFIX => (
        "当前开机自启状态: {0}",
        "目前開機自啟狀態: {0}",
        "Autostart status: {0}",
        "Status autostartu: {0}"
    ),
    AUTOSTART_USAGE_ON => ("启用开机自启", "啟用開機自啟", "Enable launch at login", "Włącz autostart"),
    AUTOSTART_USAGE_OFF => ("关闭开机自启", "關閉開機自啟", "Disable launch at login", "Wyłącz autostart"),

    // Stats / Render (render.rs + commands.rs)
    STATS_HEADER => (
        "      SilentInput 触控板遥测统计         ",
        "      SilentInput 觸控板遙測統計         ",
        "      SilentInput Touchpad Telemetry     ",
        "     SilentInput Telemetria Touchpada    "
    ),
    STATS_TRANSPORT => (" 最近传输:    {0}", " 最近傳輸:    {0}", " Transport:   {0}", " Transport:   {0}"),
    STATS_FRAMES => (" 收/发帧数:   RX {0} / TX {1}", " 收/發幀數:   RX {0} / TX {1}", " Frames:      RX {0} / TX {1}", " Ramki:       RX {0} / TX {1}"),
    STATS_CLIENT_DT => (" 手机采样间隔: {0}", " 手機取樣間隔: {0}", " Client dt:    {0}", " Próbkowanie:  {0}"),
    STATS_RX_GAP => (" 网络到达间隔: {0}", " 網路到達間隔: {0}", " RX gap:       {0}", " Odstęp RX:    {0}"),
    STATS_NET_JITTER => (" 网络额外抖动: {0}", " 網路額外抖動: {0}", " Net jitter:   {0}", " Jitter sieci: {0}"),
    STATS_TX_GAP => (" 内核输出间隔: {0}", " 核心輸出間隔: {0}", " TX gap:       {0}", " Odstęp TX:    {0}"),
    STATS_STUTTER_ROW => (
        " 卡顿次数:    >16ms {0} 次 | >24ms {1} 次 | 速度毛刺 {2} 次",
        " 卡頓次數:    >16ms {0} 次 | >24ms {1} 次 | 速度毛刺 {2} 次",
        " Stutters:    >16ms {0} | >24ms {1} | spikes {2}",
        " Zacięcia:    >16ms {0} | >24ms {1} | skoki {2}"
    ),
    STATS_UDP_ROW => (
        " UDP 丢包/乱序: 序列缺口 {0} | 乱序丢弃 {1}",
        " UDP 遺失/亂序: 序列缺口 {0} | 亂序丟棄 {1}",
        " UDP drops:   seq gaps {0} | out-of-order {1}",
        " Pakiety UDP: luki {0} | poza kolejnością {1}"
    ),
    STATS_BUFFER_ROW => (
        " 重采样缓冲:  均值 {0}ms | 最大 {1}ms | 打空 {2} 次 | 溢出丢帧 {3} 次",
        " 重取樣緩衝:  均值 {0}ms | 最大 {1}ms | 打空 {2} 次 | 溢位丟幀 {3} 次",
        " Resample:    avg {0}ms | max {1}ms | underruns {2} | overflows {3}",
        " Bufor:       śr. {0}ms | maks. {1}ms | puste {2} | przepełn. {3}"
    ),
    STATS_RECORDING_ROW => (
        " Trace 录制中: {0} (已录 {1} 帧)",
        " Trace 錄製中: {0} (已錄 {1} 幀)",
        " Recording:   {0} ({1} frames)",
        " Nagrywanie:  {0} ({1} ramek)"
    ),
    STATS_RESET_NOTICE => ("(已重置累计计数)", "(已重設累計計數)", "(Counters reset)", "(Liczniki zresetowane)"),
    REPLAY_TITLE => (
        "     SilentInput 离线 Trace 回放         ",
        "     SilentInput 離線 Trace 回放         ",
        "     SilentInput Offline Trace Replay    ",
        "   SilentInput Odtwarzanie Trace Offline "
    ),
    REPLAY_SAMPLES => (
        " Trace 样本:  {0} 帧 (传输: {1})",
        " Trace 樣本:  {0} 幀 (傳輸: {1})",
        " Samples:     {0} frames (transport: {1})",
        " Próbki:      {0} ramek (transport: {1})"
    ),
    REPLAY_RAW_SECTION => (" [原始到达直出]", " [原始到達直出]", " [Raw Pass-Through]", " [Surowe wyjście]"),
    REPLAY_RESAMPLED_SECTION => (" [125Hz 重采样]", " [125Hz 重取樣]", " [125Hz Resampled]", " [Próbkowanie 125Hz]"),
    REPLAY_TX_GAP => ("   输出间隔:  {0}", "   輸出間隔:  {0}", "   TX gap:    {0}", "   Odstęp TX: {0}"),
    REPLAY_STUTTER => (
        "   卡顿/毛刺: >16ms {0} | >24ms {1} | 速度毛刺 {2}",
        "   卡頓/毛刺: >16ms {0} | >24ms {1} | 速度毛刺 {2}",
        "   Stutters:  >16ms {0} | >24ms {1} | spikes {2}",
        "   Zacięcia:  >16ms {0} | >24ms {1} | skoki {2}"
    ),
    REPLAY_BUFFER => (
        "   缓冲表现:  均值 {0}ms | 最大 {1}ms | 打空 {2} 次 | 溢出丢帧 {3} 次 | 平均增加延迟 {4}ms",
        "   緩衝表現:  均值 {0}ms | 最大 {1}ms | 打空 {2} 次 | 溢位丟幀 {3} 次 | 平均增加延遲 {4}ms",
        "   Buffer:    avg {0}ms | max {1}ms | underruns {2} | overflows {3} | added latency {4}ms",
        "   Bufor:     śr. {0}ms | maks. {1}ms | puste {2} | przepełn. {3} | opóźnienie +{4}ms"
    ),
    ERR_REPLAY_FAILED => ("❌ 回放失败: {0}", "❌ 回放失敗: {0}", "❌ Replay failed: {0}", "❌ Odtwarzanie nie powiodło się: {0}"),
    TRACE_RECORD_START_OK => (
        "✅ 已开始录制触控板 Trace: {0}",
        "✅ 已開始錄製觸控板 Trace: {0}",
        "✅ Started touchpad trace recording: {0}",
        "✅ Rozpoczęto nagrywanie trace touchpada: {0}"
    ),
    TRACE_RECORD_STOP_HINT => (
        "   滑动测试完成后运行 `silentinput stats --stop-record` 结束录制。",
        "   滑動測試完成後執行 `silentinput stats --stop-record` 結束錄製。",
        "   Run `silentinput stats --stop-record` when finished.",
        "   Uruchom `silentinput stats --stop-record` po zakończeniu."
    ),
    ERR_RECORD_START => ("❌ 启动录制失败: {0}", "❌ 啟動錄製失敗: {0}", "❌ Failed to start recording: {0}", "❌ Nie udało się rozpocząć nagrywania: {0}"),
    TRACE_RECORD_STOPPED => (
        "✅ 已停止 Trace 录制。本次统计如下：",
        "✅ 已停止 Trace 錄製。本次統計如下：",
        "✅ Trace recording stopped. Session summary:",
        "✅ Zatrzymano nagrywanie trace. Podsumowanie:"
    ),
    ERR_RECORD_STOP => ("❌ 停止录制失败: {0}", "❌ 停止錄製失敗: {0}", "❌ Failed to stop recording: {0}", "❌ Nie udało się zatrzymać nagrywania: {0}"),

    // Logs / GUI / Install / Uninstall / Bluetooth / Reset
    LOGS_FOLLOWING_SYSTEMD => (
        "正在查看 systemd 服务日志: {0} (按 Ctrl+C 退出)",
        "正在檢視 systemd 服務日誌: {0} (按 Ctrl+C 退出)",
        "Following systemd logs for {0} (Ctrl+C to quit)",
        "Śledzenie logów systemd dla {0} (Ctrl+C aby wyjść)"
    ),
    LOGS_FILE_MISSING => ("暂无日志文件 ({0})", "暫無日誌檔案 ({0})", "No log file yet ({0})", "Brak pliku logów ({0})"),
    LOGS_FOLLOWING_FILE => (
        "正在查看日志: {0} (按 Ctrl+C 退出)",
        "正在檢視日誌: {0} (按 Ctrl+C 退出)",
        "Following log file: {0} (Ctrl+C to quit)",
        "Śledzenie pliku logów: {0} (Ctrl+C aby wyjść)"
    ),
    GUI_OPENED => (
        "🖥️ 已打开 SilentInput 控制中心。",
        "🖥️ 已開啟 SilentInput 控制中心。",
        "🖥️ Launched SilentInput Control Center.",
        "🖥️ Uruchomiono Centrum sterowania SilentInput."
    ),
    GUI_OPEN_ERR => (
        "❌ 打开控制中心失败: {0}",
        "❌ 開啟控制中心失敗: {0}",
        "❌ Failed to launch Control Center: {0}",
        "❌ Nie udało się uruchomić Centrum sterowania: {0}"
    ),
    INSTALL_SKIPPED_PKG => (
        "ℹ️ 当前通过系统安装包或独立二进制部署，无需手动执行 install.sh。",
        "ℹ️ 目前透過系統安裝套件或獨立執行檔部署，無需手動執行 install.sh。",
        "ℹ️ Installed via package manager or standalone binary; install.sh is not needed.",
        "ℹ️ Zainstalowano przez pakiet systemowy lub osobny plik; install.sh nie jest potrzebny."
    ),
    UNINSTALL_PKG_HINT => (
        "ℹ️ 当前 SilentInput 通过系统包管理器安装，请执行以下命令卸载：",
        "ℹ️ 目前 SilentInput 透過系統套件管理員安裝，請執行以下命令解除安裝：",
        "ℹ️ SilentInput was installed via package manager. Uninstall with:",
        "ℹ️ SilentInput został zainstalowany przez menedżer pakietów. Odinstaluj poleceniem:"
    ),
    UNINSTALL_MISSING_SCRIPT => (
        "ℹ️ 未找到 uninstall.sh，已停止服务；如需移除二进制请删除 ~/.local/bin/silentinput*。",
        "ℹ️ 找不到 uninstall.sh，已停止服務；如需移除執行檔請刪除 ~/.local/bin/silentinput*。",
        "ℹ️ uninstall.sh not found; daemon stopped. Remove ~/.local/bin/silentinput* manually if needed.",
        "ℹ️ Nie znaleziono uninstall.sh; zatrzymano usługę. Usuń ~/.local/bin/silentinput*, jeśli trzeba."
    ),
    BT_TITLE => (
        "         SilentInput 蓝牙状态            ",
        "         SilentInput 藍牙狀態            ",
        "        SilentInput Bluetooth Status     ",
        "       SilentInput Status Bluetooth      "
    ),
    UNKNOWN_VALUE => ("未知", "未知", "Unknown", "Nieznany"),
    BT_POWERED_ON => ("🟢 已开启", "🟢 已開啟", "🟢 Powered On", "🟢 Włączony"),
    BT_POWERED_OFF => ("🔴 已关闭", "🔴 已關閉", "🔴 Powered Off", "🔴 Wyłączony"),
    BT_LABEL_CTRL => (" 蓝牙控制器:  {0}", " 藍牙控制器:  {0}", " Controller:  {0}", " Kontroler:   {0}"),
    BT_LABEL_NAME => (" 电脑蓝牙名:  {0}", " 電腦藍牙名:  {0}", " Host Name:   {0}", " Nazwa:       {0}"),
    BT_LABEL_MAC => (" 蓝牙 MAC:    {0}", " 藍牙 MAC:    {0}", " MAC Address: {0}", " Adres MAC:   {0}"),
    BT_LABEL_CHANNEL => (
        " 伴侣信道:    RFCOMM Channel 1 (SPP 标准串口)",
        " 伴侶通道:    RFCOMM Channel 1 (SPP 標準序列埠)",
        " Companion:   RFCOMM Channel 1 (SPP Serial)",
        " Kanał:       RFCOMM kanał 1 (SPP Serial)"
    ),
    BT_GUIDE_HEADER => ("\n💡 配对指引:", "\n💡 配對指引:", "\n💡 Pairing Guide:", "\n💡 Instrukcja parowania:"),
    BT_GUIDE_1 => (
        "  1. 在手机系统蓝牙设置中配对这台电脑。",
        "  1. 在手機系統藍牙設定中配對這台電腦。",
        "  1. Pair with this PC in your phone's Bluetooth settings.",
        "  1. Sparuj z tym komputerem w ustawieniach Bluetooth telefonu."
    ),
    BT_GUIDE_2 => (
        "  2. 打开 SilentInput App，切至「蓝牙」页面选择电脑连接。",
        "  2. 開啟 SilentInput App，切至「藍牙」頁面選擇電腦連線。",
        "  2. Open SilentInput App, switch to Bluetooth, and pick this PC.",
        "  2. Otwórz aplikację SilentInput, przejdź do Bluetooth i wybierz ten komputer."
    ),
    BT_QUERY_ERR => (
        " 查询蓝牙状态失败: {0}",
        " 查詢藍牙狀態失敗: {0}",
        " Failed to query Bluetooth status: {0}",
        " Nie udało się pobrać statusu Bluetooth: {0}"
    ),
    RESET_ERR => ("❌ 恢复默认配置失败: {0}", "❌ 恢復預設設定失敗: {0}", "❌ Failed to reset config: {0}", "❌ Nie udało się zresetować konfiguracji: {0}"),
    RESET_TITLE => ("            已恢复默认配置", "            已恢復預設設定", "        Restored Factory Defaults", "     Przywrócono ustawienia fabryczne"),
    RESET_ACL => (" 访问控制模式: 🔒 仅限本机 (localhost_only)", " 存取控制模式: 🔒 僅限本機 (localhost_only)", " Access Mode:  🔒 Localhost Only (localhost_only)", " Tryb dostępu: 🔒 Tylko lokalne (localhost_only)"),
    RESET_EXPIRE => (" 密钥有效期:   ⏱️  1 小时 (1h)", " 金鑰效期:     ⏱️  1 小時 (1h)", " Key Expiry:   ⏱️  1 hour (1h)", " Ważność:      ⏱️  1 godzina (1h)"),
    RESET_PORT => (" 默认服务端口: 53318", " 預設連接埠:   53318", " Default Port: 53318", " Domyślny port:53318"),
    RESET_TLS => (" 传输加密:     TLS 开启 (WSS)", " 傳輸加密:     TLS 開啟 (WSS)", " Encryption:   TLS On (WSS)", " Szyfrowanie:  TLS wł. (WSS)"),
    RESET_USB => (" USB 免密:     已开启 (仅限 127.0.0.1)", " USB 免密:     已開啟 (僅限 127.0.0.1)", " USB Auth:     Passwordless (127.0.0.1 only)", " Tryb USB:     Bez hasła (tylko 127.0.0.1)"),
    RESET_WHITELIST => (
        " 白名单网段:   127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12",
        " 白名單網段:   127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12",
        " Whitelist:    127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12",
        " Biała lista:  127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12"
    ),
    RESET_NEW_KEY => (" 新配对密钥:   {0}", " 新配對金鑰:   {0}", " New Key:      {0}", " Nowy klucz:   {0}"),
    RESET_RESTARTING => (
        "正在重启后台服务使新配置生效...",
        "正在重啟背景服務使新設定生效...",
        "Restarting daemon to apply new settings...",
        "Restartowanie usługi, aby zastosować nowe ustawienia..."
    ),
    RESET_RESTART_MANUAL => (
        "⚠️ 请手动运行 silentinput restart 重启服务",
        "⚠️ 請手動執行 silentinput restart 重啟服務",
        "⚠️ Please run 'silentinput restart' manually",
        "⚠️ Uruchom ręcznie 'silentinput restart'"
    ),
}
