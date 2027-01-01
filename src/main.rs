use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use blink8::chip8::{Chip8, Quacks};
use blink8::frontend::audio::Beeper;
use blink8::frontend::input::{self, Action};
use blink8::frontend::window::Screen;
use clap::{Parser, ValueEnum};

const BAD_ROM: &str = "rom.ch8";
const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 60);
const HELP: &str = "\
Controls
  1234 / QWER / ASDF / ZXCV   keypad
  M     switch VIP / modern preset
  H     toggle shift uses VY
  J     toggle jump uses VX
  K     toggle load/store increments I
  L     toggle add-to-I overflow flag
  F1    show this help
  Esc   quit";

#[derive(Clone, Copy, ValueEnum)]
enum Preset {
    Vip,
    Modern,
}

/// A CHIP-8 emulator
#[derive(Parser)]
struct Args {
    /// ROM file to run
    rom: Option<PathBuf>,

    /// Pick a ROM from a numbered list
    #[arg(long, conflicts_with = "rom")]
    menu: bool,

    /// Folder the menu lists
    #[arg(long, default_value = "roms")]
    roms_dir: PathBuf,

    /// Instructions per second
    #[arg(long, default_value_t = 700, value_parser = clap::value_parser!(u32).range(60..=100_000))]
    speed: u32,

    /// Window pixels per CHIP-8 pixel
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u32).range(1..=60))]
    scale: u32,

    /// Lit pixel colour, as RRGGBB
    #[arg(long, default_value = "FFFFFF", value_parser = parse_colour)]
    fg: u32,

    /// Background colour, as RRGGBB
    #[arg(long, default_value = "000000", value_parser = parse_colour)]
    bg: u32,

    /// Beep pitch in Hz
    #[arg(long, default_value_t = 440.0)]
    tone: f32,

    /// Beep volume, 0.0 to 1.0
    #[arg(long, default_value_t = 0.4)]
    volume: f32,

    /// Turn sound off
    #[arg(long)]
    mute: bool,

    /// Quirk preset
    #[arg(long, value_enum, default_value_t = Preset::Vip)]
    preset: Preset,

    /// Override the preset: 8XY6/8XYE read VY
    #[arg(long)]
    shift_vy: Option<bool>,

    /// Override the preset: BXNN jumps with VX
    #[arg(long)]
    jump_vx: Option<bool>,

    /// Override the preset: FX55/FX65 increment I
    #[arg(long)]
    inc_i: Option<bool>,

    /// Override the preset: FX1E sets VF on overflow
    #[arg(long)]
    i_overflow: Option<bool>,
}

fn parse_colour(s: &str) -> Result<u32, String> {
    match u32::from_str_radix(s.trim_start_matches('#'), 16) {
        Ok(c) if c <= 0xFF_FFFF => Ok(c),
        _ => Err(format!("'{s}' is not an RRGGBB colour")),
    }
}

fn quirks_from(args: &Args) -> Quacks {
    let mut q = match args.preset {
        Preset::Vip => Quacks::vip(),
        Preset::Modern => Quacks::modern(),
    };
    q.shift_uses_vy = args.shift_vy.unwrap_or(q.shift_uses_vy);
    q.jump_uses_vx = args.jump_vx.unwrap_or(q.jump_uses_vx);
    q.load_store_inc_i = args.inc_i.unwrap_or(q.load_store_inc_i);
    q.add_i_overflow = args.i_overflow.unwrap_or(q.add_i_overflow);
    q
}

/// Lists the ROMs in `dir` and asks for a number.
fn pick_rom(dir: &Path) -> Result<PathBuf, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut roms: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|p| {
            p.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ch8"))
        })
        .filter(|p| p.file_name().is_some_and(|name| name != BAD_ROM))
        .collect();
    roms.sort();

    if roms.is_empty() {
        return Err(format!("no .ch8 files in {}", dir.display()));
    }
    for (n, rom) in roms.iter().enumerate() {
        println!(
            "{:>3}. {}",
            n + 1,
            rom.file_stem().unwrap_or_default().to_string_lossy()
        );
    }

    loop {
        print!("ROM number: ");
        std::io::stdout().flush().map_err(|e| e.to_string())?;

        let mut line = String::new();
        if std::io::stdin()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?
            == 0
        {
            return Err("no ROM chosen".into());
        }
        let choice = line
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1));
        if let Some(rom) = choice.and_then(|i| roms.get(i)) {
            return Ok(rom.clone());
        }
        println!("Enter a number from 1 to {}", roms.len());
    }
}

fn run(args: Args) -> Result<(), String> {
    let path = if args.menu {
        Some(pick_rom(&args.roms_dir)?)
    } else {
        args.rom.clone()
    };
    let rom = match &path {
        Some(p) => Some(std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?),
        None => None,
    };

    let mut chip8 = Chip8::new();
    chip8.quacks = quirks_from(&args);
    chip8
        .memory
        .load_rom(rom.as_deref())
        .map_err(|e| format!("can't load ROM: {e:?}"))?;

    let mut screen = Screen::new(args.scale as usize, args.fg, args.bg);
    let beeper = if args.mute {
        None
    } else {
        Beeper::new(args.tone, args.volume).ok()
    };
    println!("Press / for controls");

    let mut owed = 0;
    while screen.is_open() && !chip8.exit {
        let started = Instant::now();

        for action in input::poll(screen.window(), &mut chip8.keypad) {
            let q = &mut chip8.quacks;
            match action {
                Action::Quit => return Ok(()),
                Action::Help => {
                    println!("{HELP}");
                    continue;
                }
                Action::TogglePreset => {
                    *q = if q.shift_uses_vy {
                        Quacks::modern()
                    } else {
                        Quacks::vip()
                    };
                }
                Action::ToggleShift => q.shift_uses_vy ^= true,
                Action::ToggleJump => q.jump_uses_vx ^= true,
                Action::ToggleLoadStore => q.load_store_inc_i ^= true,
                Action::ToggleOverflow => q.add_i_overflow ^= true,
            }
            println!("{q:?}");
        }

        owed += args.speed;
        while owed >= 60 && !chip8.exit {
            chip8.step().map_err(|e| format!("emulator error: {e:?}"))?;
            owed -= 60;
        }

        chip8.timers.tick();
        if let Some(b) = &beeper {
            b.set_beeping(chip8.timers.is_beeping());
        }
        screen.draw(&chip8.display);

        std::thread::sleep(FRAME.saturating_sub(started.elapsed()));
    }
    Ok(())
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_parse() {
        assert_eq!(parse_colour("#FF8000"), Ok(0xFF8000));
        assert!(parse_colour("1000000").is_err());
        assert!(parse_colour("zzz").is_err());
    }

    #[test]
    fn override_beats_preset() {
        let args = Args::try_parse_from(["blink8", "--preset", "modern", "--shift-vy", "true"])
            .ok()
            .unwrap();
        let q = quirks_from(&args);
        assert!(q.shift_uses_vy);
        assert!(q.jump_uses_vx);
    }

    #[test]
    fn speed_is_range_checked() {
        assert!(Args::try_parse_from(["blink8", "--speed", "59"]).is_err());
    }
}
