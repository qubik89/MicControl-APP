//! `djimic` — get and set DJI microphone settings from the command line.
//!
//! One-shot by design: each invocation connects, performs the action, prints the
//! result, and exits. For a live view, run repeatedly or use the GUI.

use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use device::{DeviceManager, DeviceStatus};
use device::protocol::{TxInfo, MAX_TX};

/// How long to wait for a device to appear and send its first full status.
/// Generous on purpose: right after some changes (a Mini 2S's File format,
/// for one) the receiver takes a few seconds to report its settings again.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(12);

/// How long `get` waits for the setting asked for. The first status can
/// arrive before the transmitter block that carries some settings.
const SETTING_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Parser)]
#[command(name = "djimic", about = "Control DJI wireless microphones.", version)]
struct Cli {
    /// Target device id (its serial). Optional when exactly one is connected.
    #[arg(long, short, global = true)]
    device: Option<String>,

    /// Emit machine-readable JSON where applicable.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List connected devices.
    List,
    /// Show a device's full status.
    Status,
    /// Read one setting's current value.
    Get {
        /// Setting id, e.g. `noise-cancel`.
        setting: String,
        /// Transmitter slot (1 or 2), for a setting that targets one
        /// specific TX rather than the receiver or both transmitters at
        /// once (currently just `voice-tone`).
        #[arg(long)]
        tx: Option<usize>,
    },
    /// Change one setting.
    Set {
        /// Setting id, e.g. `noise-cancel`.
        setting: String,
        /// Value slug, e.g. `strong`.
        value: String,
        /// Transmitter slot (1 or 2), for a setting that targets one
        /// specific TX rather than the receiver or both transmitters at
        /// once (currently just `voice-tone`).
        #[arg(long)]
        tx: Option<usize>,
    },
    /// Print a troubleshooting report (DJI USB devices, what they sent and
    /// how they answered) to paste into a bug report.
    Diagnose,
    /// Put an official firmware file on a DJI Mic 2 or DJI Mic (2021).
    #[command(subcommand)]
    Firmware(FirmwareCommand),
}

#[derive(Subcommand)]
enum FirmwareCommand {
    /// List the drives the firmware could go on.
    Drives,
    /// Copy a `.bin` downloaded from dji.com to the root of a unit's drive
    /// and check the copy. Unplug the unit afterwards to start the update.
    /// The Mic 3 and the Mic Mini are updated with DJI Mimo instead.
    Install {
        /// The firmware file (`.bin`) from the model's downloads page.
        file: std::path::PathBuf,
        /// The unit's drive, e.g. `/Volumes/MIC2_TX` or `E:\`.
        #[arg(long)]
        drive: std::path::PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    // Firmware files go over USB mass storage: no receiver needed.
    if let Command::Firmware(cmd) = cli.command {
        return firmware(cmd, cli.json);
    }
    let mgr = DeviceManager::new();
    mgr.refresh();

    match cli.command {
        Command::List => list(&mgr, cli.json),
        Command::Diagnose => {
            // Give open receivers a few seconds to stream and identify.
            std::thread::sleep(Duration::from_secs(3));
            print!("{}", mgr.diagnostics(env!("CARGO_PKG_VERSION")));
            Ok(())
        }
        Command::Firmware(_) => unreachable!("handled above"),
        Command::Status => {
            let id = resolve(&mgr, cli.device.as_deref())?;
            let status = wait_identity(&mgr, &id, wait_connected(&mgr, &id)?);
            print_status(&mgr, &id, &status, cli.json)
        }
        Command::Get { setting, tx } => {
            let id = resolve(&mgr, cli.device.as_deref())?;
            let status = wait_setting(&mgr, &id, wait_connected(&mgr, &id)?, &setting, tx);
            get(&status, &setting, tx, cli.json)
        }
        Command::Set { setting, value, tx } => {
            let id = resolve(&mgr, cli.device.as_deref())?;
            wait_connected(&mgr, &id)?;
            match tx {
                Some(slot) => mgr.set_tx(&id, slot_index(slot)?, &setting, &value),
                None => mgr.set(&id, &setting, &value),
            }
            .with_context(|| format!("setting {setting} = {value}"))?;
            println!("{setting} = {value}  (sent)");
            Ok(())
        }
    }
}

fn firmware(cmd: FirmwareCommand, json: bool) -> Result<()> {
    use recordings::firmware;
    match cmd {
        FirmwareCommand::Drives => {
            let drives = firmware::drives();
            if json {
                println!("{}", serde_json::to_string_pretty(&drives)?);
            } else if drives.is_empty() {
                println!("No drives mounted. Plug in the unit over USB-C (Mic 2 receiver: without the phone adapter).");
            } else {
                for d in drives {
                    let tag = match (&d.model, d.needs_mimo) {
                        (Some(m), true) => format!("  [{m}: update it with DJI Mimo]"),
                        (Some(m), false) => format!("  [{m}]"),
                        (None, _) if d.dji_transmitter => "  [DJI transmitter]".to_string(),
                        _ => String::new(),
                    };
                    println!("{}  {}{tag}", d.name, d.path.display());
                    for b in d.bins {
                        println!("    already has {b}");
                    }
                }
            }
            Ok(())
        }
        FirmwareCommand::Install { file, drive } => {
            match firmware::check_drive(&drive) {
                Err(firmware::Error::NotADrive) => {
                    bail!("{} isn't a mounted drive; see `djimic firmware drives`", drive.display())
                }
                r => r?,
            }
            let out = firmware::install(&file, &drive, |_, _| {})?;
            if json {
                println!("{}", serde_json::to_string_pretty(&out)?);
                return Ok(());
            }
            if out.already_there {
                println!("{} is already on the drive, identical.", out.dest.display());
            } else {
                println!("Copied and checked: {} ({} bytes).", out.dest.display(), out.bytes);
            }
            for b in &out.other_bins {
                println!("Warning: {b} is also on the drive; delete it so the unit doesn't install it instead.");
            }
            println!("Now eject the drive and unplug the unit. Its status LED blinks red and green while it updates; don't power it off.");
            Ok(())
        }
    }
}

/// Validate a user-facing 1-based `--tx` slot and convert it to the 0-based
/// index the device layer uses.
fn slot_index(tx: usize) -> Result<usize> {
    match tx {
        1..=MAX_TX => Ok(tx - 1),
        _ => bail!("--tx must be 1 to {}, got {tx}", MAX_TX),
    }
}

/// Resolve the target device id, or fail with helpful guidance.
fn resolve(mgr: &DeviceManager, requested: Option<&str>) -> Result<String> {
    if let Some(id) = requested {
        return Ok(id.to_string());
    }
    if let Some(id) = mgr.only_device() {
        return Ok(id);
    }

    let probe = mgr.probe();
    let devices = mgr.list();
    if devices.is_empty() {
        if probe.permission_issue {
            print_udev_help();
            bail!("a microphone is connected but not accessible");
        }
        bail!("no microphone detected — check the USB connection");
    }
    let ids: Vec<String> = devices.iter().map(|d| d.id.clone()).collect();
    bail!("multiple devices connected; pass --device <id>. Available: {}", ids.join(", "));
}

/// Poll until the device reports a decoded heartbeat, or time out.
fn wait_connected(mgr: &DeviceManager, id: &str) -> Result<DeviceStatus> {
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    loop {
        if let Ok(status) = mgr.status(id) {
            // Identity/level pushes decode before the first status push on
            // v2 firmware; wait for the one that actually carries settings.
            if status.connected && !status.settings.is_empty() {
                return Ok(status);
            }
        }
        if Instant::now() >= deadline {
            bail!("device {id} did not report status in time");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Keep polling until `status` carries `setting`, or give up after
/// [`SETTING_TIMEOUT`] and let `get` report it as unknown.
fn wait_setting(mgr: &DeviceManager, id: &str, mut status: DeviceStatus, setting: &str, tx: Option<usize>) -> DeviceStatus {
    let has = |s: &DeviceStatus| match tx {
        Some(slot) => slot_index(slot).is_ok_and(|i| tx_setting_value(s.tx[i].as_ref(), setting).is_some()),
        None => s.settings.contains_key(setting),
    };
    // A setting this model doesn't have will never arrive: fail at once.
    if !mgr.settings(id).is_ok_and(|all| all.iter().any(|d| d.id == setting)) {
        return status;
    }
    let deadline = Instant::now() + SETTING_TIMEOUT;
    while !has(&status) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
        if let Ok(s) = mgr.status(id) {
            status = s;
        }
    }
    status
}

/// Serial numbers and firmware versions arrive in their own pushes, sometimes
/// well after the first status; give them a moment so `status` shows them.
fn wait_identity(mgr: &DeviceManager, id: &str, mut status: DeviceStatus) -> DeviceStatus {
    let deadline = Instant::now() + Duration::from_secs(2);
    let known = |s: &DeviceStatus| {
        s.rx.as_ref().is_some_and(|r| r.serial.is_some())
            && s.tx.iter().flatten().all(|t| t.serial.is_some())
    };
    while !known(&status) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
        if let Ok(s) = mgr.status(id) {
            status = s;
        }
    }
    status
}

fn list(mgr: &DeviceManager, json: bool) -> Result<()> {
    // Give freshly-attached devices a moment to announce themselves.
    let deadline = Instant::now() + Duration::from_millis(600);
    while mgr.list().is_empty() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let devices = mgr.list();

    if json {
        println!("{}", serde_json::to_string_pretty(&devices)?);
        return Ok(());
    }

    if devices.is_empty() {
        let probe = mgr.probe();
        if probe.permission_issue {
            print_udev_help();
        } else {
            println!("No devices connected.");
        }
        return Ok(());
    }
    for d in devices {
        let serial = d.rx_serial.unwrap_or_else(|| "—".into());
        let state = if d.connected { "connected" } else { "connecting" };
        println!("{}  {}  rx:{}  [{}]", d.id, d.model_name, serial, state);
    }
    Ok(())
}

fn get(status: &DeviceStatus, setting: &str, tx: Option<usize>, json: bool) -> Result<()> {
    let value = match tx {
        Some(slot) => {
            let i = slot_index(slot)?;
            tx_setting_value(status.tx[i].as_ref(), setting)
                .with_context(|| format!("unknown or unreported TX{slot} setting {setting:?}"))?
        }
        None => status
            .settings
            .get(setting)
            .cloned()
            .with_context(|| format!("unknown or unreported setting {setting:?}"))?,
    };
    if json {
        println!("{}", serde_json::json!({ setting: value }));
    } else {
        println!("{value}");
    }
    Ok(())
}

/// Read a setting that's addressed to one specific transmitter rather than
/// the shared `status.settings` map (currently just `voice-tone`).
fn tx_setting_value(tx: Option<&TxInfo>, setting: &str) -> Option<String> {
    match setting {
        "voice-tone" => tx?.voice_tone.clone(),
        _ => tx?.settings.get(setting).cloned(),
    }
}

/// Render an optional identity/level field, e.g. a TX's serial when the
/// connected firmware hasn't reported it yet (see `PROTOCOL.md`).
fn unknown<T: std::fmt::Display>(v: &Option<T>) -> String {
    v.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "unknown".to_string())
}

/// A transmitter slot's display label: its own reported product name once
/// known (e.g. `"DJI Mic Mini 2 (TX1)"`), else the bare slot number.
fn tx_label(i: usize, tx: Option<&TxInfo>) -> String {
    match tx.and_then(|t| t.product_name.as_deref()) {
        Some(name) => format!("{name} (TX{})", i + 1),
        None => format!("TX{}", i + 1),
    }
}

fn print_status(mgr: &DeviceManager, id: &str, status: &DeviceStatus, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(status)?);
        return Ok(());
    }

    println!("Device:  {id}  ({})", status.model_id);
    if let Some(rx) = &status.rx {
        println!("Receiver: serial {}  fw {}", unknown(&rx.serial), unknown(&rx.firmware));
        if let Some(b) = rx.battery {
            let charging = if rx.charging == Some(true) { ", charging" } else { "" };
            println!("          battery {b}/7 (1 = full){charging}");
        }
    }
    for (i, tx) in status.tx.iter().enumerate() {
        // Slots past the second only exist on four-transmitter receivers.
        if i >= 2 && tx.is_none() {
            continue;
        }
        let label = tx_label(i, tx.as_ref());
        match tx {
            Some(t) => println!(
                "{label}:      serial {}  fw {}  level {}  tone {}",
                unknown(&t.serial),
                unknown(&t.firmware),
                unknown(&t.level),
                unknown(&t.voice_tone)
            ),
            None => println!("{label}:      (off)"),
        }
        if let Some(t) = tx {
            if let (Some(total), Some(left)) = (t.rec_total, t.rec_remaining) {
                println!(
                    "            recording time left {:.1} h of {:.1} h",
                    f32::from(left) / 10.0,
                    f32::from(total) / 10.0
                );
            }
            for (k, v) in &t.settings {
                if k != "voice-tone" {
                    println!("            {k:<20} {v}");
                }
            }
        }
    }
    println!("NC button: {}", if status.nc_enabled { "on" } else { "off" });

    println!("\nSettings:");
    // Present them in the model's declared order where possible.
    if let Ok(defs) = mgr.settings(id) {
        for s in defs {
            if let Some(v) = status.settings.get(s.id) {
                println!("  {:<22} {}", s.label, v);
            }
        }
    } else {
        for (k, v) in &status.settings {
            println!("  {k:<22} {v}");
        }
    }
    Ok(())
}

fn print_udev_help() {
    eprintln!("A supported microphone is connected but cannot be accessed.");
    eprintln!("On Linux this is usually missing udev rules.\n");
    for step in device::udev_instructions() {
        eprintln!("  • {step}");
    }
    eprintln!("\nRule to install at {}:\n", device::UDEV_RULE_FILE);
    eprint!("{}", device::udev_rule());
}
