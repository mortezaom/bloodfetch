#!/bin/sh
# Installs the latest bloodfetch release for the current user on Linux or macOS.
#
# BLOODFETCH_INSTALL_DIR  where to put the binary (default: ~/.local/bin)
# BLOODFETCH_BASE_URL     where to download from (default: the latest GitHub release)
set -eu

die() {
  printf 'bloodfetch: %s\n' "$*" >&2
  exit 1
}

# download NAME: fetches a release file into $tmp.
download() {
  status=$(curl -sSL --retry 3 -o "$tmp/$1" -w '%{http_code}' "$base_url/$1") ||
    die "could not download $base_url/$1"
  case "$status" in
    200) ;;
    404) die "$1 not found: there is no bloodfetch release for this platform yet" ;;
    *) die "could not download $base_url/$1 (HTTP $status)" ;;
  esac
}

sha256() {
  if command -v sha256sum >/dev/null; then
    sha256sum "$1"
  else
    shasum -a 256 "$1"
  fi | cut -d ' ' -f 1
}

add_to_path() {
  line="export PATH=\"$install_dir:\$PATH\""
  case "${SHELL:-}" in
    */zsh) profile="${ZDOTDIR:-$HOME}/.zshrc" ;;
    */fish)
      profile="${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish"
      line="fish_add_path \"$install_dir\""
      ;;
    */bash)
      # macOS terminals start login shells, which skip .bashrc.
      if [ "$os" = linux ]; then
        profile="$HOME/.bashrc"
      elif [ -f "$HOME/.bash_profile" ]; then
        profile="$HOME/.bash_profile"
      else
        profile="$HOME/.profile"
      fi
      ;;
    *) profile="$HOME/.profile" ;;
  esac
  if ! grep -qsF "$line" "$profile"; then
    mkdir -p "$(dirname "$profile")"
    printf '\n%s\n' "$line" >>"$profile"
  fi
  echo "$profile adds $install_dir to PATH. Open a new terminal to use bloodfetch."
}

main() {
  base_url="${BLOODFETCH_BASE_URL:-https://github.com/mortezaom/bloodfetch/releases/latest/download}"
  install_dir="${BLOODFETCH_INSTALL_DIR:-$HOME/.local/bin}"

  case "$(uname -s)" in
    Linux) os=linux ;;
    Darwin) os=macos ;;
    *) die "unsupported system: $(uname -s) (Linux and macOS only; use install.ps1 on Windows)" ;;
  esac
  case "$(uname -m)" in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=arm64 ;;
    *) die "unsupported CPU: $(uname -m) (x86-64 and ARM64 only)" ;;
  esac
  if [ "$os" = macos ]; then
    # A shell running under Rosetta reports x86_64 on an ARM64 Mac.
    [ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" != 1 ] || arch=arm64
    version=$(sw_vers -productVersion)
    [ "${version%%.*}" -ge 15 ] || die "unsupported macOS $version (15 or newer only)"
  fi
  command -v curl >/dev/null || die "curl is required"

  asset="bloodfetch-$os-$arch"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT

  download SHA256SUMS.txt
  download "$asset"
  expected=$(awk -v name="$asset" '$2 == name { print $1 }' "$tmp/SHA256SUMS.txt")
  [ -n "$expected" ] || die "SHA256SUMS.txt has no entry for $asset"
  [ "$(sha256 "$tmp/$asset")" = "$expected" ] || die "checksum mismatch for $asset, nothing installed"

  mkdir -p "$install_dir"
  chmod 755 "$tmp/$asset"
  mv -f "$tmp/$asset" "$install_dir/bloodfetch"
  echo "Installed $("$install_dir/bloodfetch" | head -n 1) to $install_dir/bloodfetch"

  case ":$PATH:" in
    *":$install_dir:"*) ;;
    *) add_to_path ;;
  esac
}

main
