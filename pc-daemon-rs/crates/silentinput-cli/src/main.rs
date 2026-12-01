mod commands;
mod messages;
mod render;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use silentinput_core::acl::{
    add_permanent_blacklist_ip, normalize_ip_str, remove_permanent_blacklist_ip,
};
use silentinput_core::config::{load_config, save_config};
use silentinput_core::control::{
    block_ip, disconnect_all_clients, disconnect_client, unblock_all_ips, unblock_ip,
};
use silentinput_core::i18n::{resolve_locale, Locale};

use commands::{
    cmd_autostart, cmd_bluetooth, cmd_gui, cmd_install, cmd_logs, cmd_qr, cmd_reset,
    cmd_restart, cmd_start, cmd_stats, cmd_status, cmd_stop, cmd_tls, cmd_token, cmd_udp,
    cmd_uninstall,
};
use render::print_help;

#[derive(Parser)]
#[command(
    name = "silentinput",
    version,
    about = "SilentInput PC Companion",
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    #[command(visible_alias = "up")]
    Start,
    #[command(visible_alias = "down")]
    Stop,
    #[command(visible_alias = "reload")]
    Restart,
    #[command(visible_alias = "info")]
    Status,
    Stats {
        #[arg(long)]
        reset: bool,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        record: Option<String>,
        #[arg(long)]
        stop_record: bool,
        #[arg(long)]
        replay: Option<String>,
    },
    Kick { target: String },
    Block {
        ip: String,
        #[arg(short = 'p', long)]
        permanent: bool,
    },
    Unblock {
        target: String,
        #[arg(short = 'p', long)]
        permanent: bool,
    },
    #[command(visible_alias = "bt")]
    Bluetooth,
    Qr,
    Token {
        #[arg(long)]
        reset: bool,
        #[arg(long)]
        expire: Option<String>,
        #[arg(long)]
        qr: bool,
    },
    Tls { state: Option<String> },
    Udp { state: Option<String> },
    Autostart { state: Option<String> },
    Logs,
    Gui,
    Install {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    Uninstall {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    #[command(visible_alias = "v")]
    Version,
    Reset,
    Help,
}

fn localized_cli_command(locale: Locale) -> clap::Command {
    let abouts: [(&str, &str); 21] = [
        ("start", messages::CMD_START_DESC.get(locale)),
        ("stop", messages::CMD_STOP_DESC.get(locale)),
        ("restart", messages::CMD_RESTART_DESC.get(locale)),
        ("status", messages::CMD_STATUS_DESC.get(locale)),
        ("stats", messages::CMD_STATS_DESC.get(locale)),
        ("kick", messages::CMD_KICK_DESC.get(locale)),
        ("block", messages::CMD_BLOCK_DESC.get(locale)),
        ("unblock", messages::CMD_UNBLOCK_DESC.get(locale)),
        ("bluetooth", messages::CMD_BT_DESC.get(locale)),
        ("qr", messages::CMD_QR_DESC.get(locale)),
        ("token", messages::CMD_TOKEN_DESC.get(locale)),
        ("tls", messages::CMD_TLS_DESC.get(locale)),
        ("udp", messages::CMD_UDP_DESC.get(locale)),
        ("autostart", messages::CMD_AUTOSTART_DESC.get(locale)),
        ("logs", messages::CMD_LOGS_DESC.get(locale)),
        ("gui", messages::CMD_GUI_DESC.get(locale)),
        ("install", messages::CMD_INSTALL_DESC.get(locale)),
        ("uninstall", messages::CMD_UNINSTALL_DESC.get(locale)),
        ("version", messages::CMD_VERSION_DESC.get(locale)),
        ("reset", messages::CMD_RESET_DESC.get(locale)),
        ("help", messages::CMD_HELP_DESC.get(locale)),
    ];
    let mut cmd = Cli::command().about(messages::STATUS_BANNER.get(locale));
    for (name, desc) in abouts {
        cmd = cmd.mut_subcommand(name, |sub| sub.about(desc));
    }
    cmd
}

fn main() {
    let config = load_config();
    let locale = resolve_locale(&config.gui_language);
    let matches = localized_cli_command(locale).get_matches();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());

    match cli.command {
        None => {
            cmd_status(locale);
            print_help(locale);
        }
        Some(Commands::Start) => cmd_start(),
        Some(Commands::Stop) => cmd_stop(),
        Some(Commands::Restart) => cmd_restart(),
        Some(Commands::Status) => cmd_status(locale),
        Some(Commands::Stats {
            reset,
            json,
            record,
            stop_record,
            replay,
        }) => cmd_stats(reset, json, record, stop_record, replay, locale),
        Some(Commands::Kick { target }) => {
            if target.eq_ignore_ascii_case("all") {
                match disconnect_all_clients() {
                    Some(n) => println!("{}", messages::KICK_ALL_OK.fmt1(locale, &n)),
                    None => eprintln!("{}", messages::ERR_DAEMON_UNREACHABLE.get(locale)),
                }
            } else if let Ok(id) = target.parse::<u64>() {
                match disconnect_client(id) {
                    Some(n) if n > 0 => println!("{}", messages::KICK_ONE_OK.fmt1(locale, &id)),
                    Some(_) => eprintln!("{}", messages::KICK_NOT_FOUND.fmt1(locale, &id)),
                    None => eprintln!("{}", messages::ERR_DAEMON_UNREACHABLE.get(locale)),
                }
            } else {
                eprintln!("{}", messages::KICK_INVALID_TARGET.fmt1(locale, &target));
            }
        }
        Some(Commands::Block { ip, permanent }) => {
            if permanent {
                let mut config = load_config();
                let norm = normalize_ip_str(&ip);
                match add_permanent_blacklist_ip(&mut config.blacklist, &ip) {
                    Ok(inserted) => {
                        if let Err(e) = save_config(&config) {
                            eprintln!("{}", messages::ERR_SAVE_BLACKLIST.fmt1(locale, &e));
                        } else {
                            let kicked = block_ip(&norm).unwrap_or(0);
                            let _ = unblock_ip(&norm);
                            if inserted {
                                println!(
                                    "{}",
                                    messages::BLOCK_PERM_ADDED.fmt2(locale, &norm, &kicked)
                                );
                            } else {
                                println!(
                                    "{}",
                                    messages::BLOCK_PERM_EXISTS.fmt2(locale, &norm, &kicked)
                                );
                            }
                        }
                    }
                    Err(err) => eprintln!("{}", messages::BLOCK_PERM_ERR.fmt1(locale, &err)),
                }
            } else {
                match block_ip(&ip) {
                    Ok(kicked) => println!(
                        "{}",
                        messages::BLOCK_TEMP_OK.fmt3(locale, &ip, &kicked, &ip)
                    ),
                    Err(err) => eprintln!("{}", messages::BLOCK_TEMP_ERR.fmt1(locale, &err)),
                }
            }
        }
        Some(Commands::Unblock { target, permanent }) => {
            if permanent {
                let mut config = load_config();
                if target.eq_ignore_ascii_case("all") {
                    let removed = config.blacklist.len();
                    config.blacklist.clear();
                    if let Err(e) = save_config(&config) {
                        eprintln!("{}", messages::ERR_SAVE_CONFIG.fmt1(locale, &e));
                    } else {
                        let temp_removed = unblock_all_ips().unwrap_or(0);
                        println!(
                            "{}",
                            messages::UNBLOCK_PERM_CLEARED.fmt2(
                                locale,
                                &removed,
                                &temp_removed
                            )
                        );
                    }
                } else {
                    let norm = normalize_ip_str(&target);
                    let removed = remove_permanent_blacklist_ip(&mut config.blacklist, &target);
                    if removed {
                        if let Err(e) = save_config(&config) {
                            eprintln!("{}", messages::ERR_SAVE_CONFIG.fmt1(locale, &e));
                        } else {
                            let _ = unblock_ip(&norm);
                            println!("{}", messages::UNBLOCK_PERM_ONE_OK.fmt1(locale, &norm));
                        }
                    } else {
                        println!("{}", messages::UNBLOCK_PERM_NOT_FOUND.fmt1(locale, &norm));
                    }
                }
            } else if target.eq_ignore_ascii_case("all") {
                match unblock_all_ips() {
                    Some(n) => println!("{}", messages::UNBLOCK_TEMP_ALL_OK.fmt1(locale, &n)),
                    None => eprintln!("{}", messages::ERR_DAEMON_UNREACHABLE.get(locale)),
                }
            } else {
                match unblock_ip(&target) {
                    Some(n) if n > 0 => {
                        println!("{}", messages::UNBLOCK_TEMP_ONE_OK.fmt1(locale, &target));
                        let norm = normalize_ip_str(&target);
                        if load_config()
                            .blacklist
                            .iter()
                            .any(|x| normalize_ip_str(x) == norm)
                        {
                            println!(
                                "{}",
                                messages::UNBLOCK_STILL_PERMANENT.fmt2(locale, &norm, &norm)
                            );
                        }
                    }
                    Some(_) => {
                        println!("{}", messages::UNBLOCK_TEMP_NOT_LISTED.fmt1(locale, &target));
                        let norm = normalize_ip_str(&target);
                        if load_config()
                            .blacklist
                            .iter()
                            .any(|x| normalize_ip_str(x) == norm)
                        {
                            println!(
                                "{}",
                                messages::UNBLOCK_IN_PERMANENT.fmt2(locale, &norm, &norm)
                            );
                        }
                    }
                    None => eprintln!("{}", messages::ERR_DAEMON_UNREACHABLE.get(locale)),
                }
            }
        }
        Some(Commands::Bluetooth) => cmd_bluetooth(locale),
        Some(Commands::Qr) => cmd_qr(locale),
        Some(Commands::Token { reset, expire, qr }) => cmd_token(reset, expire, qr, locale),
        Some(Commands::Tls { state }) => cmd_tls(state, locale),
        Some(Commands::Udp { state }) => cmd_udp(state, locale),
        Some(Commands::Autostart { state }) => cmd_autostart(state, locale),
        Some(Commands::Logs) => cmd_logs(locale),
        Some(Commands::Gui) => cmd_gui(locale),
        Some(Commands::Install { args }) => cmd_install(args, locale),
        Some(Commands::Uninstall { args }) => cmd_uninstall(args, locale),
        Some(Commands::Version) => println!("silentinput {}", env!("CARGO_PKG_VERSION")),
        Some(Commands::Reset) => cmd_reset(locale),
        Some(Commands::Help) => print_help(locale),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use silentinput_core::i18n::ALL_LOCALES;

    #[test]
    fn localized_cli_command_parses_and_renders_help_for_all_locales() {
        for loc in ALL_LOCALES {
            let mut cmd = localized_cli_command(loc);
            let help = cmd.render_help().to_string();
            assert!(help.contains(messages::CMD_START_DESC.get(loc)));
            assert!(help.contains(messages::CMD_RESET_DESC.get(loc)));
        }
        let matches = localized_cli_command(Locale::Pl)
            .try_get_matches_from(["silentinput", "status"])
            .unwrap();
        let parsed = Cli::from_arg_matches(&matches).unwrap();
        assert!(matches!(parsed.command, Some(Commands::Status)));
    }
}
