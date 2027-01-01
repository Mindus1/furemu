<img src="assets/icon.svg" width="96" alt="">

# Hinagata

Hinagata counts the lines of files. It runs on Windows and Linux, in English and German.

## Install

The files are in the [releases](https://github.com/ferrichrome/hinagata/releases/latest).

| System | File | |
|---|---|---|
| Windows 10 and 11 | `…-windows-x64-setup.exe` | Needs no administrator. It isn't signed, so Windows may warn you. |
| Linux | `…-linux-x64.AppImage` | Allow it to run with `chmod +x`. It works from Ubuntu 22.04 on. |
| Arch Linux | `hinagata-….pkg.tar.zst` | `sudo pacman -U <file>` |

## Use

Drop files on the window, or choose them, and click **Count lines**. The files are only read.

What it does in detail is in [docs/spec.md](docs/spec.md). How to work on it is in [CONTRIBUTING.md](CONTRIBUTING.md).
