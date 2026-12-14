# jiggy

[![](https://img.shields.io/github/stars/0xdea/jiggy.svg?style=flat&color=yellow)](https://github.com/0xdea/jiggy)
[![](https://img.shields.io/crates/v/jiggy?style=flat&color=green)](https://crates.io/crates/jiggy)
[![](https://img.shields.io/crates/d/jiggy?style=flat&color=red)](https://crates.io/crates/jiggy)
[![](https://img.shields.io/badge/mastodon-%40raptor-blue.svg)](https://infosec.exchange/@raptor)
[![build](https://img.shields.io/github/actions/workflow/status/0xdea/jiggy/build.yml?label=build)](https://github.com/0xdea/jiggy/actions/workflows/build.yml)
[![doc](https://img.shields.io/docsrs/jiggy)](https://docs.rs/jiggy)

> "If I wanted the government in my house I'd buy an Alexa."
>
> -- Rick Sanchez

Jiggy is a minimalistic (but effective) cross-platform mouse jiggler written in Rust. It might be useful for a number of
"reasons."

_Disclaimer: I'm not responsible for any problems that might arise due to using this program to pretend you're "working
from home."_

![](https://raw.githubusercontent.com/0xdea/jiggy/master/.img/working-from-home.jpg)

## Features

- Minimalistic (but effective) mouse jiggler, with no setup needed.
- As implemented, mouse jiggling won't interfere with your regular activities.
- Thanks to non-invasive mouse wheel scrolling, the new Microsoft Teams should not display you as away.
- Cross-platform support for macOS, Windows, and Linux.

## See also

- <https://github.com/arkane-systems/mousejiggler>
- <https://lib.rs/crates/jiggle>
- <https://lib.rs/crates/stayawake>
- <https://lib.rs/crates/meth>

## Installing

The easiest way to get the latest release is to download a pre-built binary for Linux, macOS, or Windows (x86_64
or aarch64) from the [releases page](https://github.com/0xdea/jiggy/releases/latest). Pick the archive that matches
your system: `darwin-aarch64` for Apple Silicon Macs, `darwin-x86_64` for Intel Macs, `windows-x86_64` for most
Windows PCs, `windows-aarch64` for Windows on ARM, and `linux-x86_64` or `linux-aarch64` for Linux (check with
`uname -m`).

> [!NOTE]
> On Linux, the pre-built binaries require glibc 2.35 or later (e.g., Ubuntu 22.04 or Debian 12) and the libxdo
> library (the `libxdo3` package on Debian and Ubuntu). On macOS, they aren't signed, so you need to remove the
> quarantine attribute with `xattr -d com.apple.quarantine jiggy` before running them.

Alternatively, you can build the latest release via [crates.io](https://crates.io/crates/jiggy):

```sh
cargo install jiggy --locked
```

> [!TIP]
> If run into problems building on Linux, you need to install `libxdo-dev` or equivalent package.

## Compiling

Alternatively, you can build from [source](https://github.com/0xdea/jiggy):

```sh
git clone --depth 1 https://github.com/0xdea/jiggy
cd jiggy
cargo build --release --locked
```

> [!TIP]
> If run into problems building on Linux, you need to install `libxdo-dev` or equivalent package.

## Usage

Run jiggy as follows:

```sh
jiggy [check_interval_in_secs]
```

> [!TIP]
> On macOS, you might need to grant Accessibility privileges to your terminal application.

## Compatibility

Tested on:

- Apple macOS Tahoe 26.5.2
- Ubuntu Linux 24.04.3 LTS
- Microsoft Windows 11 23H2

## Changelog

- [CHANGELOG.md](https://github.com/0xdea/jiggy/blob/master/CHANGELOG.md)
