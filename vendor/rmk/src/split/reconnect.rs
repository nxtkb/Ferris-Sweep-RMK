// Ferris has one fixed peer per MCU. None of this state is persisted.
// A heartbeat uses the existing read-only version query, never a boot request.
// Reserve request tag 0 so a delayed probe cannot complete an APP operation.
use core::sync::atomic::{AtomicU8, AtomicU16, Ordering::Relaxed};
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Instant, Timer};

pub(super) static PROBE: Signal<crate::RawMutex, ()> = Signal::new();
pub(super) const PING: [u8; 16] = *b"NX-LINK-HEALTH\0\0";
static REPLIES: AtomicU16 = AtomicU16::new(0);

pub(super) fn received() {
    REPLIES.fetch_add(1, Relaxed);
}

#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
pub(super) enum Stage {
    Attempt,
    Radio,
    Discovery,
    Subscribe,
    Identity,
    Online,
    Timeout,
    RadioError,
    HandshakeError,
    WriteError,
    Lost,
    Stalled,
}
static PHASE: AtomicU8 = AtomicU8::new(255);
static LAST_ERROR: AtomicU8 = AtomicU8::new(255);
static COUNTS: [AtomicU16; 12] = [const { AtomicU16::new(0) }; 12];

pub(super) fn mark(stage: Stage) {
    let n = stage as u8;
    PHASE.store(n, Relaxed);
    if n >= Stage::Timeout as u8 {
        LAST_ERROR.store(n, Relaxed);
    }
    COUNTS[n as usize].fetch_add(1, Relaxed);
}

pub(super) fn report(buf: &mut [u8], flags: u8) {
    buf[..5].copy_from_slice(b"\x04NXL2");
    buf[5] = PHASE.load(Relaxed);
    buf[6] = LAST_ERROR.load(Relaxed);
    buf[7] = flags;
    for (i, v) in COUNTS.iter().enumerate() {
        buf[8 + 2 * i..10 + 2 * i].copy_from_slice(&v.load(Relaxed).to_le_bytes());
    }
}

pub(super) fn start() {
    PROBE.reset();
    REPLIES.store(0, Relaxed);
    mark(Stage::Online);
}

// Independent of the GATT reader and writer, which can both block. Exiting
// this future drops just this split session. Do not reset the host radio.
pub(super) async fn supervise(central: bool, connected: impl Fn() -> bool) {
    let mut last = Instant::now();
    let mut seen = 0;
    let mut unanswered = 0;
    let mut peer_probes = false;
    loop {
        Timer::after_secs(2).await;
        if !connected() {
            mark(Stage::Lost);
            return;
        }
        let count = REPLIES.load(Relaxed);
        if count != seen {
            seen = count;
            last = Instant::now();
            peer_probes = true;
            unanswered = 0;
        }
        if !central {
            // Old centrals never send PING. Keep mixed-version pairs working.
            if peer_probes && last.elapsed() >= Duration::from_secs(75) {
                mark(Stage::Stalled);
                return;
            }
            continue;
        }
        let period = if unanswered > 0 {
            4
        } else if crate::state::current_sleep_state() {
            40
        } else {
            12
        };
        if last.elapsed() >= Duration::from_secs(period) {
            if unanswered == 3 {
                mark(Stage::Stalled);
                return;
            }
            PROBE.signal(());
            last = Instant::now();
            unanswered += 1;
        }
    }
}

// Keep the last specific transport error when the enclosing task exits.
pub(super) fn finish(verified: bool) {
    if PHASE.load(Relaxed) < Stage::Timeout as u8 {
        mark(if verified {
            Stage::Lost
        } else {
            Stage::HandshakeError
        });
    }
}
