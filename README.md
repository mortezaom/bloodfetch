# bloodfetch

A minimal system info tool for Windows, Linux and macOS, written in [Blood](https://github.com/anomalyco/blood).

```text
       ▄█▄         me@thinkpad
      ▄███▄       os        Debian GNU/Linux 13 (trixie)
     ▄█████▄      host      ThinkPad X1 Carbon Gen 9
    ▄███████▄     kernel    6.12.57+deb13-amd64
   ▄█████████▄    uptime    3h 12m
  █████████████   shell     zsh
  █████████████   terminal  xterm-kitty
  ▀███████████▀   cpu       11th Gen Intel Core i7-1165G7 @ 2.80GHz
    ▀▀█████▀▀     memory    5.2 / 15.4 GiB
```

The drop and labels are blood red. A fact it can't read is left out. There is nothing to configure: the only option is `--version`, and `NO_COLOR` turns colour off.

## Install

There is no release yet, so these commands stop with a "not found" message until the first one.

Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/mortezaom/bloodfetch/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/mortezaom/bloodfetch/main/install.ps1 | iex
```

Both scripts download the latest release, verify its SHA-256, install for the current user only and add bloodfetch to `PATH`. Set `BLOODFETCH_INSTALL_DIR` to install somewhere other than `~/.local/bin` or `%LOCALAPPDATA%\Programs\bloodfetch`.

## Supported platforms

| System | x86-64 | ARM64 |
| --- | --- | --- |
| Linux, any distribution | yes | yes |
| macOS 15 or newer | yes | yes |
| Windows 10 or 11 | yes | yes |

## Build

Install Blood 0.0.23 and Clang 16 or newer, then:

```sh
blood test
blood run
```

## Release

1. Change `VERSION` in `main.blood` and push to `main`.
2. On GitHub, open **Actions**, then **build**, choose **Run workflow** and pick `main`.

The run builds and tests all six targets, creates the tag `vX.Y.Z` from `VERSION`, and publishes the binaries, their `.zip` files and `SHA256SUMS.txt`. It fails if that version is already released.
