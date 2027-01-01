# Packaging

An app is finished when somebody can install it without knowing what a terminal is.

## What a release has

| System | File | Made by |
|---|---|---|
| Windows 10 and 11, x64 | `App-v1.2.0-windows-x64-setup.exe` | `windows/build.sh`, Inno Setup |
| Linux, x64, from glibc 2.35 on | `App-v1.2.0-linux-x64.AppImage` | `linux/build.sh`, in Ubuntu 22.04 |
| Arch Linux | `app-1.2.0-1-x86_64.pkg.tar.zst` | `linux/arch/build.sh` |
| macOS 15 and newer, if there is a Mac app | `App-v1.2.0-macos-universal.dmg` | `mac/build.sh` |
| all | `SHA256SUMS` | `release.yml` |

Each script takes a version and a folder: `windows/build.sh 1.2.0 dist`. Without a release, that is how a package is tried.

`release.yml` names every file and refuses to publish if one is missing. A new kind of package goes in there, too.

## Windows

- Installs for the user, not for the computer, so nobody needs an administrator.
- Speaks the languages of the app and takes the one of Windows.
- An entry in the start menu, none on the desktop, no autostart.
- Removing it leaves settings and everything the user put there. It asks to close the app if that is running.
- It isn't signed, and Windows may warn. The README says so. A certificate costs money every year; it is worth it once strangers install the app.
- The AppId never changes. It is how Windows knows that a newer version belongs to the same app.
- If the AppId of an app that is out has to change after all, the setup takes over the old entry, or Windows lists the app twice, and removing the old one takes the files of the new one along. Before it copies anything (`CurStepChanged`, `ssInstall`), it looks for `<old AppId>_is1` among the installed apps of the user. If its `InstallLocation` is the folder that the setup installs into, it deletes `unins000.exe`, `unins000.dat` and that entry. `windows/check.ps1` then makes such an entry before it installs, and fails if it is still there afterwards.

## Linux

- The AppImage is built on the oldest system it should run on, because it needs at least the glibc of that.
- Libraries that not every desktop has are inside, found through `rpath` and not through `LD_LIBRARY_PATH`, which programs started by the app would inherit.
- The package for Arch is built from the source of the tag, as everybody there expects.
- Graphics, Wayland and the portal come from the system.

## macOS

- One app for Apple and Intel processors, in a disk image with a link to the applications.
- Without an Apple account it has only a signature of its own, and macOS refuses the first start until the user allows it under Privacy & Security. The README explains that with a picture.
- A Homebrew cask can come later. Its formula is in a repository of its own, and the release updates it.

## Checked before it is out

Each package is installed, started and removed on a clean system, where nothing helps it by accident:

| Script | Checks |
|---|---|
| `windows/check.ps1` | installs twice, as an update does; finds the start menu entry; a window appears; won't be removed while it runs; leaves the user's files |
| `linux/check.sh` | no library is missing on Ubuntu 22.04 and Fedora, or Arch; its own libraries are used; a window appears |

They don't run where the app is installed already, because they would remove it.

## Licenses

The program contains the code of its libraries, and most of their licenses want their text to go along. `THIRD-PARTY.md` has the direct ones with what they are for, all others with their license, and every text once. It ships in every package. `cargo about` collects the texts. `deny.toml` stops a license that isn't in the list, so the file is looked at when that happens and before each release.

## Updates

An app that can be downloaded should be able to replace itself. The starter doesn't do that yet, because it is worth its code only once the app has users. Cartlift has it, in `src/update/`, and this is how it works there:

1. Once a day the app asks GitHub for a small list, `update.txt`, of the newest release.
2. The list has the version, and for each package its size and SHA-256. It is **signed** with a key whose public half is in the app and whose secret half is only in the `release` environment.
3. A list without a valid signature, or with an older version, is ignored.
4. If there is a newer version, the sidebar says so. Nothing is downloaded before a click.
5. The package is downloaded beside the program, and its size and checksum are compared.
6. The new program is started once with `--version`. One that doesn't run on this computer doesn't replace one that does.
7. The old one is renamed, the new one takes its name, and if that fails the old one gets its name back.
8. The new version starts. Once its window is there, it removes the old one.

What to look out for:

- Whether the folder can be written to is known before the download.
- Nothing else may start during the exchange, and closing the window waits for it.
- Virus scanners hold a file that was just started. Renaming tries again for a second or two.
- A package from pacman doesn't replace itself. It only says that there is something newer.
- The installer writes no version into the list of installed apps, because it would be wrong after the first update.
- The job that signs may not write to the repository, and the one that publishes doesn't know the key.
- The environment gives the key only to tags that begin with `v`. A run on `main` doesn't get it, so `release.yml` starts a second workflow on the tag, `gh workflow run publish.yml --ref "$TAG"`, which builds, signs and publishes. A tag set by a workflow starts nothing by itself.
- On the Mac, [Sparkle](https://sparkle-project.org) does all of this.
- A test replaces a real program with another one, on every system.
