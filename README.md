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

## Build from source

With [Blood](https://github.com/anomalyco/blood) installed:

```sh
git clone https://github.com/mortezaom/bloodfetch
cd bloodfetch
blood build -o bloodfetch
```

## Credits

The look comes from [Blood](https://blood-lang.org), and the logo shapes from [Simple Icons](https://simpleicons.org). All logos belong to their owners.

## Licence

[MIT](LICENSE)
