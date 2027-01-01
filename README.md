# Blink8

A CHIP-8 emulator written in Rust.

## Features

- VIP and modern quirk presets, each quirk switchable while running
- Delay and sound timers at 60 Hz, with a square-wave beeper
- Adjustable speed, window scale, colours, tone and volume
- Numbered ROM menu

## Install

### Download a release

Grab the archive for your system from the [latest release](../../releases/latest), unpack it and run `blink8` from a terminal.

| System | Archive ends in |
|---|---|
| Linux x86_64 | `x86_64-unknown-linux-gnu.tar.gz` |
| Linux ARM64 | `aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `x86_64-pc-windows-msvc.zip` |
| macOS, Apple Silicon | `aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` |

```sh
./blink8 path/to/game.ch8        # Linux and macOS
.\blink8.exe path\to\game.ch8     # Windows (PowerShell)
```

The Linux builds need glibc 2.35 or newer.

To check that a download was built by this repository's workflow, use the [GitHub CLI](https://cli.github.com):

```sh
gh attestation verify <downloaded-file> --repo <owner>/Blink8
```

### Security warnings

The binaries are not signed with a Windows or Apple certificate, so your system may warn you or block them. Only continue if you downloaded the file from this repository's releases page.

- **Windows:** if SmartScreen says it protected your PC, click **More info**, then **Run anyway**.
- **macOS:** try to run it once, then open **System Settings > Privacy & Security** and click **Open Anyway**. You can instead remove the quarantine flag with `xattr -d com.apple.quarantine blink8`.

### Build from source

If there is no release for your system, build it yourself with a recent stable Rust toolchain.

On Linux, install the development packages first. On Debian or Ubuntu:

```sh
sudo apt install build-essential pkg-config libasound2-dev libx11-dev libxcursor-dev libxkbcommon-dev libwayland-dev
```

Then, from the repository root:

```sh
cargo build --release
cargo run --release -- path/to/game.ch8
cargo run --release -- --menu
cargo run --release -- --help
```

The binary ends up in `target/release/`.

## Options

| Option                                               | Default            | Meaning                                  |
| ---------------------------------------------------- | ------------------ | ---------------------------------------- |
| `--menu`                                             | off                | Pick a ROM from a list                   |
| `--roms-dir <DIR>`                                   | `roms`             | Folder the menu lists                    |
| `--speed <N>`                                        | `700`              | Instructions per second (60 to 100000)   |
| `--scale <N>`                                        | `30`               | Window pixels per CHIP-8 pixel (1 to 60) |
| `--fg`, `--bg`                                       | `FFFFFF`, `000000` | Colours as RRGGBB                        |
| `--tone <HZ>`                                        | `440`              | Beep pitch                               |
| `--volume <V>`                                       | `0.4`              | Beep volume, 0.0 to 1.0                  |
| `--mute`                                             | off                | Turn sound off                           |
| `--preset <vip\|modern>`                             | `vip`              | Quirk preset                             |
| `--shift-vy`, `--jump-vx`, `--inc-i`, `--i-overflow` | from preset        | Override one quirk (`true` or `false`)   |

## Controls

The CHIP-8 keypad maps onto the left side of a QWERTY keyboard:

```
 CHIP-8            Keyboard
 1 2 3 C           1 2 3 4
 4 5 6 D           Q W E R
 7 8 9 E           A S D F
 A 0 B F           Z X C V
```

| Key   | Action                         |
| ----- | ------------------------------ |
| `/`   | Show help                      |
| `M`   | Switch VIP / modern preset     |
| `H`   | Toggle shift uses VY           |
| `J`   | Toggle jump uses VX            |
| `K`   | Toggle load/store increments I |
| `L`   | Toggle add-to-I overflow flag  |
| `Esc` | Quit                           |

## Quirks

| Quirk                       | VIP | Modern |
| --------------------------- | --- | ------ |
| `8XY6` / `8XYE` shift VY    | yes | no     |
| `BXNN` jumps with VX        | no  | yes    |
| `FX55` / `FX65` increment I | yes | no     |
| `FX1E` sets VF on overflow  | no  | yes    |

## Extra opcodes

- `00FD` exits the emulator.
- `0BEE` fills the screen.

## Testing

```sh
cargo test
```

The `tests/` folder holds [Timendus' CHIP-8 test ROMs](https://github.com/Timendus/chip8-test-suite) for manual checks:

```sh
cargo run --release -- tests/6-keypad.ch8
```

## Architecture

The core (`src/chip8`) knows nothing about windows or audio. The frontend feeds it key states and reads back the display and timers.

```
                      +----------------------+
                      |       main.rs        |
                      |  CLI, 60 Hz loop     |
                      +----------+-----------+
                                 |
            +--------------------+--------------------+
            v                                         v
+------------------------+              +---------------------------+
|   frontend             |   keys       |   chip8 (core)            |
|                        | -----------> |                           |
|  input.rs   (minifb)   |              |  mod.rs      CPU state    |
|  window.rs  (minifb)   | <----------- |  opcodes.rs  execute      |
|  audio.rs   (rodio)    |   display,   |  memory.rs   4 KiB, font  |
|                        |   timers     |  display.rs  64 x 32      |
+------------------------+              |  keypad.rs   16 keys      |
                                        |  timers.rs   delay, sound |
                                        |  error.rs    error types  |
                                        +---------------------------+
```

### One frame

```
 poll input --> run speed/60 instructions --> tick timers
     ^                                            |
     |                                            v
 sleep to 16.7 ms <-- draw screen <-------- update beeper
```

### One instruction

```
 read 2 bytes at PC --> PC += 2 --> decode nibbles --> execute
```

### Memory map

```
 0x000 +---------------------+
       | reserved            |
 0x050 | font (80 bytes)     |
 0x0A0 | reserved            |
 0x200 +---------------------+
       | ROM and working RAM |
 0xFFF +---------------------+
```
