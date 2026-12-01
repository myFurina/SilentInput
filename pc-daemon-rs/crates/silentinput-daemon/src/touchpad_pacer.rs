use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use silentinput_core::touchpad::{TouchpadResampler, TouchpadTelemetry, RESAMPLE_TICK_MS};

use crate::input::{InputController, TouchContact};

pub fn clock_monotonic_ns() -> u64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts);
    }
    (ts.tv_sec.max(0) as u64)
        .saturating_mul(1_000_000_000)
        .saturating_add(ts.tv_nsec.max(0) as u64)
}

pub fn monotonic_us() -> u64 {
    clock_monotonic_ns() / 1_000
}

fn sleep_until_monotonic_ns(deadline_ns: u64) {
    let req = libc::timespec {
        tv_sec: (deadline_ns / 1_000_000_000) as libc::time_t,
        tv_nsec: (deadline_ns % 1_000_000_000) as libc::c_long,
    };
    loop {
        let rc = unsafe {
            libc::clock_nanosleep(
                libc::CLOCK_MONOTONIC,
                libc::TIMER_ABSTIME,
                &req,
                std::ptr::null_mut(),
            )
        };
        if rc != libc::EINTR {
            break;
        }
    }
}

enum TouchpadPacerCmd {
    Frame {
        conn_id: u64,
        contacts: Vec<TouchContact>,
        client_ts_us: Option<u32>,
        arrival_ns: u64,
    },
    ReleaseConn {
        conn_id: u64,
    },
}

#[derive(Default)]
struct PacerInbox {
    cmds: VecDeque<TouchpadPacerCmd>,
    shutdown: bool,
}

/// Dedicated high-precision `clock_nanosleep` 125 Hz pacer feeding smoothed touch frames to `InputController`.
pub struct TouchpadPacer {
    shared: Arc<(Mutex<PacerInbox>, Condvar)>,
    thread: Mutex<Option<JoinHandle<()>>>,
    telemetry: Arc<TouchpadTelemetry>,
}

impl TouchpadPacer {
    pub fn spawn(
        input: Arc<dyn InputController>,
        telemetry: Arc<TouchpadTelemetry>,
    ) -> Arc<Self> {
        let shared = Arc::new((Mutex::new(PacerInbox::default()), Condvar::new()));
        let thread_shared = Arc::clone(&shared);
        let thread_telemetry = Arc::clone(&telemetry);
        let handle = std::thread::Builder::new()
            .name("si-tp-pacer".to_string())
            .spawn(move || run_touchpad_pacer_thread(thread_shared, input, thread_telemetry))
            .expect("spawn si-tp-pacer thread");
        Arc::new(Self {
            shared,
            thread: Mutex::new(Some(handle)),
            telemetry,
        })
    }

    pub fn telemetry(&self) -> &Arc<TouchpadTelemetry> {
        &self.telemetry
    }

    pub fn push_frame(
        &self,
        conn_id: u64,
        contacts: Vec<TouchContact>,
        client_ts_us: Option<u32>,
    ) {
        let (lock, cvar) = &*self.shared;
        let mut inbox = lock.lock().unwrap_or_else(|e| e.into_inner());
        if inbox.shutdown {
            return;
        }
        inbox.cmds.push_back(TouchpadPacerCmd::Frame {
            conn_id,
            contacts,
            client_ts_us,
            arrival_ns: clock_monotonic_ns(),
        });
        cvar.notify_one();
    }

    pub fn release_connection(&self, conn_id: u64) {
        let (lock, cvar) = &*self.shared;
        let mut inbox = lock.lock().unwrap_or_else(|e| e.into_inner());
        if inbox.shutdown {
            return;
        }
        inbox.cmds.push_back(TouchpadPacerCmd::ReleaseConn { conn_id });
        cvar.notify_one();
    }

    pub fn shutdown(&self) {
        {
            let (lock, cvar) = &*self.shared;
            let mut inbox = lock.lock().unwrap_or_else(|e| e.into_inner());
            inbox.shutdown = true;
            cvar.notify_all();
        }
        if let Some(handle) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = handle.join();
        }
    }
}

impl Drop for TouchpadPacer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run_touchpad_pacer_thread(
    shared: Arc<(Mutex<PacerInbox>, Condvar)>,
    input: Arc<dyn InputController>,
    telemetry: Arc<TouchpadTelemetry>,
) {
    let (lock, cvar) = &*shared;
    let origin_ns = clock_monotonic_ns();
    let tick_ns = (RESAMPLE_TICK_MS * 1_000_000.0) as u64;
    let mut resampler = TouchpadResampler::default();
    let mut next_tick_ns: Option<u64> = None;
    let mut local_cmds = Vec::with_capacity(16);

    let to_ms = |ns: u64| -> f64 { ns.saturating_sub(origin_ns) as f64 / 1_000_000.0 };

    loop {
        let was_idle = next_tick_ns.is_none();
        if let Some(deadline_ns) = next_tick_ns {
            sleep_until_monotonic_ns(deadline_ns);
        }

        let should_exit = {
            let mut inbox = lock.lock().unwrap_or_else(|e| e.into_inner());
            if was_idle {
                while inbox.cmds.is_empty() && !inbox.shutdown {
                    inbox = cvar.wait(inbox).unwrap_or_else(|e| e.into_inner());
                }
            }
            local_cmds.extend(inbox.cmds.drain(..));
            inbox.shutdown
        };

        if should_exit {
            break;
        }

        for cmd in local_cmds.drain(..) {
            match cmd {
                TouchpadPacerCmd::Frame {
                    conn_id,
                    contacts,
                    client_ts_us,
                    arrival_ns,
                } => {
                    let outcome =
                        resampler.push(conn_id, contacts, client_ts_us, to_ms(arrival_ns));
                    telemetry.record_resampler(outcome);
                }
                TouchpadPacerCmd::ReleaseConn { conn_id } => {
                    resampler.release_connection(conn_id);
                    input.release_connection_touchpad(conn_id);
                }
            }
        }

        if !resampler.has_pending() {
            next_tick_ns = None;
            continue;
        }

        let now_ns = clock_monotonic_ns();
        let step_ns = next_tick_ns.map_or(now_ns, |d| now_ns.max(d));
        if let Some((cid, contacts)) = resampler.step(to_ms(step_ns)) {
            telemetry.record_tx(cid, step_ns / 1_000, &contacts);
            input.apply_touchpad_frame(cid, &contacts);
        }

        if !resampler.has_pending() {
            next_tick_ns = None;
        } else if was_idle {
            let delay_ms = resampler
                .next_playout_delay_ms(to_ms(now_ns))
                .unwrap_or(RESAMPLE_TICK_MS);
            let delay_ns = ((delay_ms * 1_000_000.0) as u64).max(1_000_000);
            next_tick_ns = Some(now_ns + delay_ns);
        } else if now_ns > step_ns + tick_ns * 2 {
            next_tick_ns = Some(now_ns + tick_ns);
        } else {
            next_tick_ns = Some(step_ns + tick_ns);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::test_support::MockInputController;

    fn c(id: u16, x: u16, y: u16) -> TouchContact {
        TouchContact { pointer_id: id, x, y }
    }

    #[test]
    fn pacer_thread_emits_and_shuts_down_cleanly() {
        let input = Arc::new(MockInputController {
            has_uinput: false,
            ..Default::default()
        });
        input.ready.store(false, std::sync::atomic::Ordering::Release);
        let tel = Arc::new(TouchpadTelemetry::new());
        let pacer = TouchpadPacer::spawn(
            Arc::clone(&input) as Arc<dyn InputController>,
            Arc::clone(&tel),
        );

        pacer.push_frame(9, vec![c(0, 4100, 4200)], Some(1000));
        std::thread::sleep(Duration::from_millis(25));
        pacer.push_frame(9, Vec::new(), Some(25_000));
        std::thread::sleep(Duration::from_millis(25));
        pacer.release_connection(9);
        std::thread::sleep(Duration::from_millis(15));
        pacer.shutdown();

        let frames = input.touchpad_frames.lock().unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0], (9, vec![c(0, 4100, 4200)]));
        assert_eq!(frames[1], (9, Vec::new()));
        assert_eq!(*input.touchpad_releases.lock().unwrap(), vec![9]);
        assert_eq!(tel.snapshot(false).tx_frames, 1);
    }
}
