use std::fmt::Write as _;

use silentinput_core::i18n::Locale;
use silentinput_core::touchpad::{PercentileStats, TouchpadMetricsSnapshot, TraceReplayReport};

use crate::messages;

pub fn render_help(locale: Locale) -> String {
    format!(
        r#"
{}
  silentinput start                 - {}
  silentinput stop                  - {}
  silentinput restart               - {}
  silentinput status                - {}
  silentinput stats                 - {}
  silentinput kick <id|all>         - {}
  silentinput block <ip> [-p]       - {}
  silentinput unblock <ip|all> [-p] - {}
  silentinput bluetooth             - {}
  silentinput qr                    - {}
  silentinput token                 - {}
  silentinput tls                   - {}
  silentinput udp                   - {}
  silentinput autostart             - {}
  silentinput reset                 - {}
  silentinput logs                  - {}
  silentinput gui                   - {}
  silentinput install               - {}
  silentinput uninstall             - {}
"#,
        messages::HELP_HEADER.get(locale),
        messages::CMD_START_DESC.get(locale),
        messages::CMD_STOP_DESC.get(locale),
        messages::CMD_RESTART_DESC.get(locale),
        messages::CMD_STATUS_DESC.get(locale),
        messages::CMD_STATS_DESC.get(locale),
        messages::CMD_KICK_DESC.get(locale),
        messages::CMD_BLOCK_DESC.get(locale),
        messages::CMD_UNBLOCK_DESC.get(locale),
        messages::CMD_BT_DESC.get(locale),
        messages::CMD_QR_DESC.get(locale),
        messages::CMD_TOKEN_DESC.get(locale),
        messages::CMD_TLS_DESC.get(locale),
        messages::CMD_UDP_DESC.get(locale),
        messages::CMD_AUTOSTART_DESC.get(locale),
        messages::CMD_RESET_DESC.get(locale),
        messages::CMD_LOGS_DESC.get(locale),
        messages::CMD_GUI_DESC.get(locale),
        messages::CMD_INSTALL_DESC.get(locale),
        messages::CMD_UNINSTALL_DESC.get(locale),
    )
}

pub fn print_help(locale: Locale) {
    print!("{}", render_help(locale));
}

pub fn format_pct(p: &PercentileStats) -> String {
    if p.count == 0 {
        "-".to_string()
    } else {
        format!(
            "P50 {:.1}ms | P95 {:.1}ms | P99 {:.1}ms | Max {:.1}ms ({})",
            p.p50_ms, p.p95_ms, p.p99_ms, p.max_ms, p.count
        )
    }
}

pub fn render_stats_table(snap: &TouchpadMetricsSnapshot, locale: Locale) -> String {
    let transport = if snap.last_transport.is_empty() {
        "-"
    } else {
        snap.last_transport.as_str()
    };
    let buf_avg = format!("{:.1}", snap.buffer_avg_ms);
    let buf_max = format!("{:.1}", snap.buffer_max_ms);

    let mut out = String::new();
    let _ = writeln!(out, "=========================================");
    let _ = writeln!(out, "{}", messages::STATS_HEADER.get(locale));
    let _ = writeln!(out, "=========================================");
    let _ = writeln!(out, "{}", messages::STATS_TRANSPORT.fmt1(locale, &transport));
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_FRAMES.fmt2(locale, &snap.rx_frames, &snap.tx_frames)
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_CLIENT_DT.fmt1(locale, &format_pct(&snap.client_dt))
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_RX_GAP.fmt1(locale, &format_pct(&snap.rx_gap))
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_NET_JITTER.fmt1(locale, &format_pct(&snap.net_jitter))
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_TX_GAP.fmt1(locale, &format_pct(&snap.tx_gap))
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_STUTTER_ROW.fmt3(
            locale,
            &snap.stutter_gt16ms,
            &snap.stutter_gt24ms,
            &snap.vel_spike_count,
        )
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_UDP_ROW.fmt2(locale, &snap.udp_seq_gaps, &snap.udp_ooo_drops)
    );
    let _ = writeln!(
        out,
        "{}",
        messages::STATS_BUFFER_ROW.fmt(
            locale,
            &[
                &buf_avg,
                &buf_max,
                &snap.underrun_count,
                &snap.overflow_drop_count,
            ]
        )
    );
    if let Some(path) = &snap.recording_path {
        let _ = writeln!(
            out,
            "{}",
            messages::STATS_RECORDING_ROW.fmt2(locale, path, &snap.recorded_frames)
        );
    }
    let _ = writeln!(out, "=========================================");
    out
}

pub fn print_stats_table(snap: &TouchpadMetricsSnapshot, locale: Locale) {
    print!("{}", render_stats_table(snap, locale));
}

pub fn render_trace_replay_report(report: &TraceReplayReport, locale: Locale) -> String {
    let buf_avg = format!("{:.1}", report.resampled.buffer_avg_ms);
    let buf_max = format!("{:.1}", report.resampled.buffer_max_ms);
    let added_lat = format!("{:.1}", report.avg_added_latency_ms);

    let mut out = String::new();
    let _ = writeln!(out, "=========================================");
    let _ = writeln!(out, "{}", messages::REPLAY_TITLE.get(locale));
    let _ = writeln!(out, "=========================================");
    let _ = writeln!(
        out,
        "{}",
        messages::REPLAY_SAMPLES.fmt2(locale, &report.total_records, &report.transport)
    );
    let _ = writeln!(out, "{}", messages::REPLAY_RAW_SECTION.get(locale));
    let _ = writeln!(
        out,
        "{}",
        messages::REPLAY_TX_GAP.fmt1(locale, &format_pct(&report.raw.tx_gap))
    );
    let _ = writeln!(
        out,
        "{}",
        messages::REPLAY_STUTTER.fmt3(
            locale,
            &report.raw.stutter_gt16ms,
            &report.raw.stutter_gt24ms,
            &report.raw.vel_spike_count,
        )
    );
    let _ = writeln!(out, "{}", messages::REPLAY_RESAMPLED_SECTION.get(locale));
    let _ = writeln!(
        out,
        "{}",
        messages::REPLAY_TX_GAP.fmt1(locale, &format_pct(&report.resampled.tx_gap))
    );
    let _ = writeln!(
        out,
        "{}",
        messages::REPLAY_STUTTER.fmt3(
            locale,
            &report.resampled.stutter_gt16ms,
            &report.resampled.stutter_gt24ms,
            &report.resampled.vel_spike_count,
        )
    );
    let _ = writeln!(
        out,
        "{}",
        messages::REPLAY_BUFFER.fmt(
            locale,
            &[
                &buf_avg,
                &buf_max,
                &report.resampled.underrun_count,
                &report.resampled.overflow_drop_count,
                &added_lat,
            ]
        )
    );
    let _ = writeln!(out, "=========================================");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use silentinput_core::i18n::ALL_LOCALES;

    #[test]
    fn all_cli_messages_are_complete_and_placeholder_consistent() {
        for (key, msg) in messages::ALL_CLI_MESSAGES {
            for loc in ALL_LOCALES {
                let val = msg.get(loc);
                assert!(
                    !val.trim().is_empty(),
                    "CLI message {key} is blank for {loc:?}"
                );
                assert!(
                    !val.contains("{}"),
                    "CLI message {key} uses unindexed '{{}}' for {loc:?}"
                );
                for idx in 0..5 {
                    let marker = format!("{{{idx}}}");
                    assert_eq!(
                        val.matches(&marker).count(),
                        msg.en.matches(&marker).count(),
                        "CLI message {key} placeholder {marker} mismatch for {loc:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn render_help_and_stats_support_all_four_locales() {
        let sample = TouchpadMetricsSnapshot {
            rx_frames: 120,
            tx_frames: 118,
            client_dt: PercentileStats {
                count: 100,
                p50_ms: 8.0,
                p95_ms: 8.3,
                p99_ms: 9.1,
                max_ms: 11.2,
            },
            rx_gap: PercentileStats::default(),
            net_jitter: PercentileStats::default(),
            tx_gap: PercentileStats::default(),
            stutter_gt16ms: 1,
            stutter_gt24ms: 0,
            vel_spike_count: 0,
            udp_seq_gaps: 0,
            udp_ooo_drops: 0,
            buffer_avg_ms: 4.5,
            buffer_max_ms: 9.2,
            underrun_count: 0,
            overflow_drop_count: 0,
            last_transport: "lan_udp".to_string(),
            recording_path: Some("/tmp/trace.jsonl".to_string()),
            recorded_frames: 42,
        };

        for loc in ALL_LOCALES {
            let help = render_help(loc);
            assert!(help.contains("silentinput start"));
            assert!(help.contains(messages::HELP_HEADER.get(loc)));
            assert!(help.contains(messages::CMD_BT_DESC.get(loc)));

            let stats = render_stats_table(&sample, loc);
            assert!(stats.contains("lan_udp"));
            assert!(stats.contains("RX 120 / TX 118"));
            assert!(stats.contains("P50 8.0ms"));
            assert!(stats.contains("/tmp/trace.jsonl"));
            assert!(!stats.contains("{0}"));
            assert!(!stats.contains("{1}"));
        }

        let replay = TraceReplayReport {
            total_records: 50,
            transport: "usb".to_string(),
            avg_added_latency_ms: 3.5,
            raw: sample.clone(),
            resampled: sample,
        };
        for loc in ALL_LOCALES {
            let rendered = render_trace_replay_report(&replay, loc);
            assert!(rendered.contains("50"));
            assert!(rendered.contains("usb"));
            assert!(!rendered.contains("{4}"));
        }
    }
}
