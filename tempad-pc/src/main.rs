use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::thread;
use std::time::Duration;

type HmacSha256 = Hmac<Sha256>;

// Replace with your tablet's serial from `adb devices` before building.
const TABLET_SERIAL: &str = "REPLACE_WITH_TABLET_SERIAL";
// Must match SHARED_SECRET in TemPadData.java. Rotate before public publishing.
const SHARED_SECRET: &str = "TVA-TEMPAD-KEY-2026-CHANGE-ME";
const PORT: u16 = 9000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// Virtual-key codes for global Windows media & volume control
const VK_VOLUME_MUTE: u8 = 0xAD;
const VK_VOLUME_DOWN: u8 = 0xAE;
const VK_VOLUME_UP: u8 = 0xAF;
const VK_MEDIA_NEXT_TRACK: u8 = 0xB0;
const VK_MEDIA_PREV_TRACK: u8 = 0xB1;
const VK_MEDIA_PLAY_PAUSE: u8 = 0xB3;
const KEYEVENTF_KEYUP: u32 = 0x0002;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    fn to_u64(self) -> u64 {
        ((self.high as u64) << 32) | (self.low as u64)
    }
}

#[repr(C)]
struct MemoryStatusEx {
    dw_length: u32,
    dw_memory_load: u32,
    ull_total_phys: u64,
    ull_avail_phys: u64,
    ull_total_page_file: u64,
    ull_avail_page_file: u64,
    ull_total_virtual: u64,
    ull_avail_virtual: u64,
    ull_avail_extended_virtual: u64,
}

#[link(name = "user32")]
extern "system" {
    fn keybd_event(b_vk: u8, b_scan: u8, dw_flags: u32, dw_extra_info: usize);
    fn LockWorkStation() -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    fn GetSystemTimes(
        lp_idle_time: *mut FileTime,
        lp_kernel_time: *mut FileTime,
        lp_user_time: *mut FileTime,
    ) -> i32;
}

fn main() {
    println!("[TEMPAD-PC] Watching strictly for USB tablet {TABLET_SERIAL}...");
    loop {
        if !is_tablet_online() {
            thread::sleep(Duration::from_secs(3));
            continue;
        }

        if !setup_adb_forward() {
            eprintln!("[TEMPAD-PC] adb forward failed; retrying...");
            thread::sleep(Duration::from_secs(3));
            continue;
        }

        match run_session() {
            Ok(()) => println!("[TEMPAD-PC] Session closed. Waiting for reconnect..."),
            Err(err) => eprintln!("[TEMPAD-PC] {err}. Retrying..."),
        }
        thread::sleep(Duration::from_secs(2));
    }
}

fn is_tablet_online() -> bool {
    let Ok(out) = Command::new("adb")
        .arg("devices")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return false;
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout.lines().any(|line| {
        let mut parts = line.split_whitespace();
        matches!((parts.next(), parts.next()), (Some(s), Some("device")) if s == TABLET_SERIAL)
    })
}

fn setup_adb_forward() -> bool {
    let port_spec = format!("tcp:{PORT}");
    Command::new("adb")
        .args(["-s", TABLET_SERIAL, "forward", &port_spec, &port_spec])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn run_session() -> Result<(), String> {
    let addr = format!("127.0.0.1:{PORT}");
    let stream = TcpStream::connect(&addr).map_err(|e| format!("connect error: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .map_err(|e| format!("timeout error: {e}"))?;

    let mut writer = stream.try_clone().map_err(|e| format!("clone error: {e}"))?;
    let mut reader = BufReader::new(stream);

    // 1. Challenge-Response Handshake
    let mut challenge_line = String::new();
    for _ in 0..10 {
        match reader.read_line(&mut challenge_line) {
            Ok(0) => return Err("tablet closed socket before challenge".into()),
            Ok(_) => break,
            Err(ref e)
                if e.kind() == std::io::ErrorKind::TimedOut
                    || e.kind() == std::io::ErrorKind::WouldBlock =>
            {
                continue
            }
            Err(e) => return Err(format!("read challenge failed: {e}")),
        }
    }
    let hex_nonce = challenge_line
        .trim()
        .strip_prefix("CHALLENGE:")
        .ok_or("missing CHALLENGE header")?;
    let nonce = hex_decode(hex_nonce).ok_or("bad hex nonce")?;

    let mut mac =
        HmacSha256::new_from_slice(SHARED_SECRET.as_bytes()).map_err(|_| "hmac init failed")?;
    mac.update(&nonce);
    let sig_hex = hex_encode(&mac.finalize().into_bytes());

    writeln!(writer, "AUTH:{sig_hex}").map_err(|e| format!("send AUTH failed: {e}"))?;
    writer.flush().map_err(|e| format!("flush AUTH failed: {e}"))?;

    let mut verdict = String::new();
    reader
        .read_line(&mut verdict)
        .map_err(|e| format!("read verdict failed: {e}"))?;
    if verdict.trim() != "AUTH_OK" {
        return Err(format!("handshake rejected: {}", verdict.trim()));
    }
    println!("[TEMPAD-PC] USB deck authenticated & linked.");

    // 2. Main loop: execute allowlisted commands + push CPU/RAM stats every ~2s
    let mut prev_times = sample_cpu_times();
    let mut ticks: u32 = 0;
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => return Ok(()), // Unplugged / closed
            Ok(_) => {
                if let Some(cmd) = line.trim().strip_prefix("CMD|") {
                    let ack = handle_command(cmd);
                    writeln!(writer, "ACK|{ack}").map_err(|e| format!("write ack: {e}"))?;
                    writer.flush().map_err(|e| format!("flush ack: {e}"))?;
                }
            }
            Err(ref e)
                if e.kind() == std::io::ErrorKind::TimedOut
                    || e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(format!("read loop: {e}")),
        }

        ticks += 1;
        if ticks >= 4 {
            ticks = 0;
            let (cpu, next_times) = calc_cpu_pct(prev_times);
            prev_times = next_times;
            let ram = read_ram_pct();
            writeln!(writer, "STAT|{cpu}|{ram}|THINKPAD")
                .map_err(|e| format!("write stat: {e}"))?;
            writer.flush().map_err(|e| format!("flush stat: {e}"))?;
        }
    }
}

fn handle_command(cmd: &str) -> &'static str {
    match cmd {
        "VOL_UP" => {
            tap_vk(VK_VOLUME_UP);
            "VOL +"
        }
        "VOL_DOWN" => {
            tap_vk(VK_VOLUME_DOWN);
            "VOL -"
        }
        "MUTE" => {
            tap_vk(VK_VOLUME_MUTE);
            "MUTE TOGGLED"
        }
        "PLAY_PAUSE" => {
            tap_vk(VK_MEDIA_PLAY_PAUSE);
            "PLAY / PAUSE"
        }
        "NEXT" => {
            tap_vk(VK_MEDIA_NEXT_TRACK);
            "NEXT TRACK"
        }
        "PREV" => {
            tap_vk(VK_MEDIA_PREV_TRACK);
            "PREV TRACK"
        }
        "OPEN_VSCODE" => {
            let _ = Command::new("cmd")
                .args(["/C", "code"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            "LAUNCHED VS CODE"
        }
        "OPEN_TERM" => {
            let _ = Command::new("cmd")
                .args(["/C", "start", "wt"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            "LAUNCHED TERMINAL"
        }
        "OPEN_YT" => {
            let _ = Command::new("explorer")
                .arg("https://www.youtube.com")
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            "OPENED YOUTUBE"
        }
        "JARVIS" => {
            // Hook your Friday / Jarvis launcher path here once built
            "JARVIS HOOK STANDBY"
        }
        "LOCK_PC" => {
            unsafe {
                LockWorkStation();
            }
            "WORKSTATION LOCKED"
        }
        _ => "BLOCKED (NOT ALLOWLISTED)",
    }
}

fn tap_vk(vk: u8) {
    unsafe {
        keybd_event(vk, 0, 0, 0);
        keybd_event(vk, 0, KEYEVENTF_KEYUP, 0);
    }
}

fn sample_cpu_times() -> (u64, u64, u64) {
    let mut idle = FileTime::default();
    let mut kernel = FileTime::default();
    let mut user = FileTime::default();
    unsafe {
        GetSystemTimes(&mut idle, &mut kernel, &mut user);
    }
    (idle.to_u64(), kernel.to_u64(), user.to_u64())
}

fn calc_cpu_pct(prev: (u64, u64, u64)) -> (u32, (u64, u64, u64)) {
    let cur = sample_cpu_times();
    let d_idle = cur.0.saturating_sub(prev.0);
    let d_kernel = cur.1.saturating_sub(prev.1);
    let d_user = cur.2.saturating_sub(prev.2);
    let total = d_kernel.saturating_add(d_user);
    let busy = total.saturating_sub(d_idle);
    let pct = if total == 0 { 0 } else { (busy * 100) / total };
    (pct as u32, cur)
}

fn read_ram_pct() -> u32 {
    let mut mem = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut mem) };
    if ok != 0 { mem.dw_memory_load } else { 0 }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let chars: Vec<char> = s.chars().collect();
    for pair in chars.chunks(2) {
        let hi = pair[0].to_digit(16)?;
        let lo = pair[1].to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}
