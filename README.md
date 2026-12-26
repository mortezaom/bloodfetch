<div align="center">

# bloodfetch

**Your system at a glance, in blood red.**

<img src="assets/preview.png" alt="bloodfetch in a terminal" width="640">

</div>

A small, fast system info tool for Windows, macOS and Linux. One file, nothing to configure, written in [Blood](https://github.com/anomalyco/blood).

## Install

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/mortezaom/bloodfetch/main/install.ps1 | iex
```

**macOS and Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/mortezaom/bloodfetch/main/install.sh | sh
```

Open a new terminal and run `bloodfetch`. To update, run the install command again.

You can also download it from [Releases](https://github.com/mortezaom/bloodfetch/releases/latest). It runs on Windows 10 and 11, macOS 15 and newer, and any Linux distribution, on both x86-64 and ARM64.

## Logos

bloodfetch picks the logo for your system.

<img src="assets/logos.png" alt="The logos for Windows, macOS and 29 Linux distributions, and the blood drop for anything else">

## Experimental Rust build

The Rust port runs alongside the original source. Installers and releases still use Blood.
With stable Rust 1.88 or newer, run these commands from the repository root.

```sh
cargo test --locked
cargo build --release --locked
./target/release/bloodfetch
```

On Windows run `target\release\bloodfetch.exe`. See [benchmarks](BENCHMARK.md) for measurements and limitations.

## Build from source

### 1. Install Blood

You need Clang 16 or newer. Windows also needs the Visual Studio C++ Build Tools.

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/anomalyco/blood/v0.0.23/tools/install/install.ps1 -OutFile install-blood.ps1
powershell -ExecutionPolicy Bypass -File install-blood.ps1 -Version 0.0.23
```

**macOS and Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/anomalyco/blood/v0.0.23/tools/install/install.sh | sh -s -- --version 0.0.23
export PATH="$HOME/.blood/bin:$PATH"
```

See the [Blood repository](https://github.com/anomalyco/blood) for more about the language and the systems it runs on.

### 2. Build bloodfetch

```sh
git clone https://github.com/mortezaom/bloodfetch
cd bloodfetch
blood build -o bloodfetch
```

Then run `./bloodfetch`, or `.\bloodfetch.exe` on Windows.

## Credits

The look comes from [Blood](https://blood-lang.org), and the logo shapes from [Simple Icons](https://simpleicons.org). All logos belong to their owners.

## Licence

[MIT](LICENSE)
