//! The plugin's log: one file for every module (`log/<name>.log` in the plugin's folder), plain lines, flushed per
//! line -- every crash in the project was read from the last lines of it -- except under a burst: past 300 lines in
//! a second the writes stay buffered and the next window says so (src/Core/Log.cpp's rule, kept as it was: a
//! diagnostic in a hot path once made head tracking stutter through per-line flushes alone).
use crate::paths::{self, Folder};
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;

static FILE_NAME: OnceLock<String> = OnceLock::new();
static SINK: Mutex<Option<BufWriter<File>>> = Mutex::new(None);
static WINDOW_COUNT: AtomicU32 = AtomicU32::new(0);
static WINDOW_START: AtomicU64 = AtomicU64::new(0);

/// The log file's name in log/ (default `cyberpunkvrport.log`); set before the first line or not at all.
pub fn set_file_name(name: &str) {
    let _ = FILE_NAME.set(name.to_string());
}

fn open() -> Option<BufWriter<File>> {
    let name = FILE_NAME.get().map(String::as_str).unwrap_or("cyberpunkvrport.log");
    let path = paths::file(Folder::Log, name);
    // the previous launch's log kept beside it (<name>.prev.log): a game that died without a crash report (an abort
    // leaves none) keeps its last lines through the next start
    if path.exists() {
        let previous = path.with_extension("prev.log");
        let _ = std::fs::remove_file(&previous);
        let _ = std::fs::rename(&path, &previous);
    }
    // "w" with _SH_DENYNO: truncated per launch, readable and writable by others while open.
    let file = OpenOptions::new().write(true).create(true).truncate(true).open(path).ok()?;
    Some(BufWriter::with_capacity(64 * 1024, file))
}

/// Writes `text` as it is (callers end their lines with '\n', as the C++ `Log` format strings do).
/// LOG-03: without DEBUG only a failure or a crash line is written (the file is made new all the same).
pub fn write(text: &str) {
    let keep = debug_for_lines() || keeps_without_debug(text);
    let Ok(mut sink) = SINK.lock() else { return };
    if sink.is_none() {
        *sink = open();
    }
    if !keep {
        return;
    }
    let Some(out) = sink.as_mut() else { return };
    // SAFETY: plain Win32 call.
    let now = unsafe { GetTickCount64() };
    let start = WINDOW_START.load(Ordering::Relaxed);
    if now.wrapping_sub(start) >= 1000 {
        let burst = WINDOW_COUNT.swap(0, Ordering::Relaxed);
        WINDOW_START.store(now, Ordering::Relaxed);
        if burst > 300 {
            let _ = write!(
                out,
                "Log: {burst} lines in the previous second -- flush coalesced. Something is logging from a hot path.\n"
            );
        }
    }
    // CVR_LOG_QPC (tests only): each entry headed by the QPC clock in seconds, to line the log up with frame traces
    if crate::hitch::log_qpc() {
        let _ = write!(out, "{{{:.4}}} ", crate::hitch::now_s());
    }
    let _ = out.write_all(text.as_bytes());
    if WINDOW_COUNT.fetch_add(1, Ordering::Relaxed) < 300 {
        let _ = out.flush();
    }
}

/// Everything buffered out to the file (at unload).
pub fn flush() {
    if let Ok(mut sink) = SINK.lock() {
        if let Some(out) = sink.as_mut() {
            let _ = out.flush();
        }
    }
}

/// `log!("[area] text {}\n", x)`: formats and writes one entry to the plugin's log.
#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => {
        $crate::log::write(&::std::format!($($arg)*))
    };
}

/// The launcher's DEBUG tick-box, as the debug gate last applied it.
static DEBUG_ON: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// LOG-03: the debug gate has been applied (until then DEBUG_ON says nothing).
static GATE_SET: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
pub(crate) fn set_debug(on: bool) {
    DEBUG_ON.store(on, core::sync::atomic::Ordering::Relaxed);
    GATE_SET.store(true, core::sync::atomic::Ordering::Relaxed);
}

/// LOG-03: DEBUG for the log's own test: verbose(), and until the debug gate is applied the DEBUG the launcher saved.
fn debug_for_lines() -> bool {
    verbose() || (!GATE_SET.load(core::sync::atomic::Ordering::Relaxed) && saved_launcher_debug())
}

/// config\vrport-launcher.ini's debug value, read once (the lines written before the debug gate is applied).
fn saved_launcher_debug() -> bool {
    static SAVED: OnceLock<bool> = OnceLock::new();
    *SAVED.get_or_init(|| {
        std::fs::read(paths::file(Folder::Config, "vrport-launcher.ini"))
            .is_ok_and(|raw| launcher_debug_value(&String::from_utf8_lossy(&raw)))
    })
}

/// `debug=N` or `debug = N` on a line of its own, read as cvr-settings' launcher.rs reads it (sscanf "debug = %d":
/// the line starts with "debug", spaces may stand round '=', then a whole number); the last such line counts, nonzero
/// is on.
pub(crate) fn launcher_debug_value(text: &str) -> bool {
    let mut on = false;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("debug") else { continue };
        let Some(rest) = rest.trim_start().strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        let digits = rest.strip_prefix(['+', '-']).unwrap_or(rest);
        let n = digits.bytes().take_while(u8::is_ascii_digit).count();
        if n > 0 {
            on = digits[..n].bytes().any(|b| b != b'0');
        }
    }
    on
}

/// LOG-03: the words of a failure. A word counts at the start of a word ("errors", not "terror"), and not where the
/// line counts none of it (one of NONE as either of the two words before it, or 0 right after it: "0 failed",
/// "no errors", "(failed 0)", "errors=0", "missing: 0").
const FAILURE_WORDS: [&str; 20] = [
    "fail", "error", "panic", "exception", "abort", "fatal", "could not", "couldn't", "cannot", "can't", "unable to",
    "not installed", "denied", "corrupt", "invalid", "timed out", "warning", "missing", "not found", "mismatch",
];
const NONE: [&str; 6] = ["0", "no", "zero", "without", "none", "never"];
/// LOG-03: the lines of a crash record, written whatever they say.
const CRASH_LINES: [&str; 6] = ["[panic]", "[DRED]", "[D3D12]", "[crash-probe] AV", "[crash-probe] #", "[crash-probe]   r14"];
/// ... but for DRED's two startup lines.
const NOT_CRASH_LINES: [&str; 2] = ["[DRED] Enabled", "[DRED] Tracking"];
/// LOG-03: lines that only sound like failures, written with DEBUG only: the mono capture's refusal while a loading
/// screen shows (every launch), the built-in Lua host left out by design (every launch), the debug gate's own lines,
/// the melee probes' answers and the scanner's aim error.
const QUIET: [&str; 6] = [
    "OpenXRManager: Mono capture failed.",
    "the built-in Lua host is not installed",
    "Debug gate: ",
    "[melee-flinch] the struck",
    "[melee-nudge] the pressed",
    "[scanner-gaze] circle locks on",
];

fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// One of NONE as either of the two words before `at` (punctuation round a word set aside).
fn counted_none_before(lower: &str, at: usize) -> bool {
    lower[..at]
        .split_whitespace()
        .rev()
        .take(2)
        .any(|w| NONE.contains(&w.trim_matches(|c: char| !c.is_ascii_alphanumeric())))
}

/// 0 right after the word that starts at `end`'s word: the rest of the word, spaces, '=' or ':', spaces, then 0 that
/// is not the start of a longer number ("0.5", "05").
fn zero_after(lower: &[u8], end: usize) -> bool {
    let mut i = end;
    while i < lower.len() && word_byte(lower[i]) {
        i += 1;
    }
    while i < lower.len() && lower[i] == b' ' {
        i += 1;
    }
    if i < lower.len() && (lower[i] == b'=' || lower[i] == b':') {
        i += 1;
    }
    while i < lower.len() && lower[i] == b' ' {
        i += 1;
    }
    if i >= lower.len() || lower[i] != b'0' {
        return false;
    }
    let next = lower.get(i + 1).copied();
    !(next.is_some_and(|b| b.is_ascii_digit()) || (next == Some(b'.') && lower.get(i + 2).is_some_and(u8::is_ascii_digit)))
}

/// LOG-03: the first failure word of `text`, as counted above (None: no failure in it).
pub(crate) fn failure_word(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    for word in FAILURE_WORDS {
        let mut from = 0;
        while let Some(found) = lower[from..].find(word) {
            let at = from + found;
            from = at + 1;
            if at > 0 && word_byte(bytes[at - 1]) {
                continue;
            }
            if counted_none_before(&lower, at) || zero_after(bytes, at + word.len()) {
                continue;
            }
            return Some(word);
        }
    }
    None
}

/// LOG-03: a line written without DEBUG: a crash record's, or a failure's (not one of QUIET).
pub(crate) fn keeps_without_debug(text: &str) -> bool {
    if QUIET.iter().any(|q| text.contains(q)) {
        return false;
    }
    if CRASH_LINES.iter().any(|c| text.starts_with(c)) && !NOT_CRASH_LINES.iter().any(|c| text.starts_with(c)) {
        return true;
    }
    failure_word(text).is_some()
}

/// The verbose diagnostics (the launcher's DEBUG, or CVR_LOG_VERBOSE=1 in the environment): the lines written on
/// every state change or every few seconds -- the hands' contacts, the pass statistics, the presents -- that a
/// release log leaves out. Startup, failures and one-time lines are always written.
pub fn verbose() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    DEBUG_ON.load(core::sync::atomic::Ordering::Relaxed) || *ENV.get_or_init(|| std::env::var("CVR_LOG_VERBOSE").is_ok_and(|v| v == "1"))
}

/// `vlog_to!(f, ...)`: a line given to the log function `f` (a `fn(&str)`) only with the verbose diagnostics on.
#[macro_export]
macro_rules! vlog_to {
    ($f:path, $($arg:tt)*) => {
        if $crate::log::verbose() {
            $f(&::std::format!($($arg)*))
        }
    };
}
/// `vlog!(...)`: a `log!` line written only with the verbose diagnostics on (the format is not even built otherwise).
#[macro_export]
macro_rules! vlog {
    ($($arg:tt)*) => {
        if $crate::log::verbose() {
            $crate::log::write(&::std::format!($($arg)*))
        }
    };
}

#[cfg(test)]
mod tests {
    use super::{failure_word, keeps_without_debug, launcher_debug_value};

    #[test]
    fn failures_are_written_without_debug() {
        for line in [
            "OpenXRManager: Failed to create XrSession (res=-2)\n",
            "[engine-stereo-dlss] eye 1 evaluate failed (0xBAD00005)\n",
            "[hooks] 3 of 120 FAILED -- the features behind them are absent, not degraded.\n",
            "[input] the game's r6\\config input files could not be read: the port's bindings are not added\n",
            "[nr] the port's DLSS 5 helper nvngx_dlssnr.dll is missing or would not load\n",
            "[sdk-layout] MISMATCH Entity size: SDK 0x40, game 0x48\n",
            "Overlay fence wait timed out (present, 2000 ms) -- continuing.\n",
            "[tweaks] 12 records from config\\tweaks in 2 level(s): 10 created, 4 flats written, 2 errors, 0 native tweak(s) (read 1.0 ms, applied 0.2 ms)\n",
            "[script-hooks] a hook panicked; the call goes on\n",
            "InstallOSHooks: Warning: user32.dll not found in process!\n",
            "[melee] a deflected bullet keeps the game's crosshair line: the camera could not be read (MEL-37)\n",
        ] {
            assert!(keeps_without_debug(line), "{line}");
        }
    }

    #[test]
    fn counts_of_none_are_not_failures() {
        for line in [
            "[archive] manifest: 4 factories, 2 animation setups on 2 targets, 9 patches, 0 missing\n",
            "[tweaks] 12 records from config\\tweaks in 2 level(s): 10 created, 4 flats written, 0 errors, 0 native tweak(s)\n",
            "[sdk-layout] 40 classes (0 not in RTTI), 300 fields checked: 0 size and 0 offset mismatches (2 SDK fields RTTI does not list)\n",
            "[xrloop] xrWaitFrame 90 started / 90 returned (failed 0) | xrEndFrame 90 (failed 0) | PAIRED 1:1\n",
            "[shaders] 62 of 62 compiled, errors=0\n",
            "[stereo] hooks: 41 installed, failures: 0\n",
            "[eyegaze] no errors this minute\n",
            "[tweaks] on-foot capsule radius 0.25 m: 6 states set, 0 not found\n",
            "[audit] the plugin ran without errors\n",
        ] {
            assert_eq!(failure_word(line), None, "{line}");
            assert!(!keeps_without_debug(line), "{line}");
        }
        // a count that is not none is a failure
        assert!(keeps_without_debug("[xrloop] xrWaitFrame 90 started / 89 returned (failed 1) | PAIRED 1:1\n"));
        assert!(keeps_without_debug("[archive] manifest: 4 factories, 9 patches, 2 missing\n"));
        assert!(keeps_without_debug("[calib] fit error 0.5 mm, over the limit\n"));
    }

    #[test]
    fn crash_records_are_written_without_debug() {
        for line in [
            "[panic] index out of bounds at crates/cvr-ffi/src/x.rs:1:2\n",
            "[DRED] Device removed detected. presentHr=0x887A0005 reason=0x887A0006 device=0x1\n",
            "[DRED] Breadcrumb[0] queue=1 list=2 completed=3/9 op=Draw(1) after=Copy(2) queuePtr=0x1 listPtr=0x2\n",
            "[D3D12] ERROR id=921 cat=8 thread=1234: the resource is in use\n",
            "[crash-probe] AV at 0x7ff6 (exe+0x10); rcx 0x0 (null), rdx 0x1, r14 0x2, rbp 0x3; exe 0x4, plugin 0x5\n",
            "[crash-probe] #01 exe+0x10 (0x7ff6)\n",
            "[crash-probe]   r14+0x8 = 0x0 null\n",
        ] {
            assert!(keeps_without_debug(line), "{line}");
        }
        assert!(!keeps_without_debug("[DRED] Enabled (settings1): AutoBreadcrumbs+PageFault+BreadcrumbContext\n"));
        assert!(!keeps_without_debug("[DRED] Tracking D3D12 device 000001DCD937E5F0\n"));
        assert!(!keeps_without_debug("[crash-probe] installed Some(1) (from Rust)\n"));
    }

    #[test]
    fn startup_settings_and_play_lines_are_left_out() {
        for line in [
            "Debug gate: launcher DEBUG=0 -> 41 probes silenced. Flip one live in x64dbg if you need a single probe without restarting.\n",
            "Debug gate: the lines of play (fingers, snap turns, grips, shots, melee, the watch, eye tracking, loot, the scanner) and the snap-turn and recoil probe files are written only with DEBUG; startup, failures, settings and crash lines stay (LOG-02)\n",
            "Debug gate: without the launcher's DEBUG only failures and crash lines are written to this log; startup, settings, load and play lines only with DEBUG, which the VR patch scripts read from shared slot 156 (LOG-03)\n",
            "[lua] the built-in Lua host is not installed: the port's CET mods are Rust's\n",
            "OpenXRManager: Mono capture failed. serial=3901 views=(1,1)\n",
            "[settings] vrport.ini: 1 line(s) this build has no key for kept as they were\n",
            "[CyberpunkVRPort_Weapon] a new player (load 1 of this launch): the swings and the throw start over (MEL-22)\n",
            "[Holster] weapons forbidden here: the holsters and grenades hidden (from Rust)\n",
            "[scanner-gaze] circle locks on: 1 locks, 1328 ms average, 0 flickers (gone within 300 ms); on-target error 0.00 deg average; depth 3.7 m\n",
            "[melee-flinch] the struck head could not be pushed: both hands hold it, or its rig has no such part (MEL-03)\n",
            "[melee-nudge] the pressed arm could not be moved: a hand holds it, or its rig has no such part (MEL-25)\n",
            "[stereo] [vrcam] the view is not in the authored list\n",
            "[driving] crash/bump knocks on: the wheel shakes when the car hits something\n",
            "[terrorists] the terrorists' hideout is marked\n",
        ] {
            assert!(!keeps_without_debug(line), "{line}");
        }
    }

    #[test]
    fn launcher_debug_is_read_as_the_launcher_reads_it() {
        assert!(!launcher_debug_value("width=2800\nheight=2816\nhmd_type=13\ncustom_res=0\ndebug=0\nshow_launcher=1\n"));
        assert!(launcher_debug_value("width=2800\r\ndebug=1\r\nshow_launcher=1\r\n"));
        assert!(launcher_debug_value("debug = 7\n"));
        assert!(launcher_debug_value("debug=0\ndebug=1\n"));
        assert!(!launcher_debug_value("debug=1\ndebug=0\n"));
        assert!(!launcher_debug_value("debug_view=1\n debug=1\ndebug=\ndebug=x\n"));
        assert!(!launcher_debug_value(""));
    }
}
