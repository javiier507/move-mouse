# Move Mouse

A Rust and [Slint](https://slint.dev/) desktop application that moves the operating-system pointer. It is the Rust version of `../move-mouse-python`: a single executable, with no interpreter. The interface is in English.

The application is licensed under the [MIT License](./LICENSE). The [Inter](https://rsms.me/inter/) font is included under the SIL Open Font License 1.1.

## Prerequisites

- [Rust](https://rustup.rs/) 1.95 or newer: required by Slint 1.19. This project uses edition 2024 and is tested with Rust 1.99.1.
- On Linux, to compile: gcc, pkg-config, and Fontconfig. On Fedora:

```bash
sudo dnf install gcc pkgconf-pkg-config fontconfig-devel
```

At run time the window uses the Wayland or X11 libraries and xkbcommon. A desktop install already provides them.

- Moving the pointer requires read and write access to `/dev/uinput`. The RPM package installs the rule below in `/usr/lib/udev/rules.d/` and reloads udev, so it needs none of these steps. Otherwise, if the device does not exist: `sudo modprobe uinput`. If it exists but access is missing, on a local systemd desktop install this rule (also in `packaging/linux/`) as `/etc/udev/rules.d/70-move-mouse-uinput.rules`:

```udev
SUBSYSTEM=="misc", KERNEL=="uinput", TAG+="uaccess", OPTIONS+="static_node=uinput"
```

```bash
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput
```

Those commands apply the permission to the active graphical session. If it does not take effect, log out and back in. This access can create virtual input devices: grant it only to trusted local users. Do not use `chmod 666` or run the application with `sudo`.

- On Windows, to compile with the default `x86_64-pc-windows-msvc` toolchain: the Microsoft C++ build tools and the Windows SDK, which provide the linker (`link.exe`). Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the "Desktop development with C++" workload; `rustup-init` offers to install them on a machine that lacks them.

- Windows and macOS builds are produced on those systems, with the same Cargo commands. On macOS, moving the pointer requires authorizing the application in System Settings → Privacy & Security → Accessibility. Real behavior has been verified on Linux.

## Quick start

From the repository root:

```bash
cargo run     # debug window; needs a graphical session
cargo test    # does not move the pointer or open a window, and needs no graphical session
```

## Useful commands

```bash
cargo run                          # debug
cargo run --release                # window built with the release profile
cargo test                         # tests; they do not move the pointer
cargo test -- --ignored            # real uinput device and desktop idle time; these do not move the pointer either
cargo fmt
cargo clippy
cargo build --release              # target/release/move-mouse (move-mouse.exe on Windows)
cargo portable                     # Linux, compatible with glibc 2.31 or newer
```

`cargo build --release` produces a single executable: the interface, icons, and fonts are compiled into it.

`cargo portable` is an alias in `.cargo/config.toml`. A `cargo build --release` binary requires a glibc at least as new as the one on the build machine; the alias builds against glibc 2.31 (Ubuntu 20.04, Debian 11, Fedora 32, and later). The result is `target/x86_64-unknown-linux-gnu/release/move-mouse`. Once:

```bash
cargo install --locked cargo-zigbuild
python3 -m pip install --user ziglang    # or the zig package from your distribution
```

The Windows executable is built on Windows and the macOS executable on macOS, with `cargo build --release`. On Windows the result is `target\release\move-mouse.exe`; the release build opens no console window. The executable icon is embedded from `assets/icons/move-mouse.ico`.

## Application icon

The application icon is the header badge: a 32x32 tile, corner radius 9, filled with the accent color `#147D70`, and `assets/mouse.svg` drawn at 18x18 in the center. That glyph is a square vector, so the icon is rasterized from it.

- The window icon is `assets/app-icon.svg`, set on the Slint window. On Wayland the compositor uses the desktop entry instead, so the application id is `move-mouse` (the name of `packaging/linux/move-mouse.desktop`).
- Windows embeds `assets/icons/move-mouse.ico` in the executable during the build.
- The RPM installs the hicolor PNGs and the scalable SVG under the name `move-mouse`.
- macOS takes the Dock and Finder icon from an application bundle. A raw executable has no icon slot. After `cargo build --release` on macOS:

```bash
packaging/macos/bundle-app.sh   # target/release/Move Mouse.app
```

The bundle icon is a full-bleed variant of the same mark (`assets/app-icon-macos.svg`). The Dock applies its own rounded mask, so the image fills the square.

Regenerate every file after changing the glyph, the tile size, or the accent color:

```bash
python3 packaging/render-icons.py
```

The script needs `rsvg-convert`, `icotool`, and `png2icns` (the `librsvg2-bin`, `icoutils`, and `icnsutils` packages on Debian and Ubuntu).

## Release builds

The [Build](./.github/workflows/build.yml) GitHub Actions workflow runs only on demand: Actions → Build → Run workflow, or `gh workflow run build.yml`. It attaches three artifacts to the run:

- `move-mouse-windows-x86_64`: `move-mouse.exe`.
- `move-mouse-linux-x86_64-rpm`: an RPM for Fedora and RHEL-like distributions. It installs the binary in `/usr/bin`, a desktop entry, the icon, and the `/dev/uinput` udev rule.
- `move-mouse-linux-x86_64-tar`: the portable Linux binary (glibc 2.31 or newer), the udev rule, and `share/` with the desktop entry and hicolor icons, for other distributions. Copy `share/` to `/usr/share` to register the launcher icon.

The RPM is built locally after `cargo portable`, with `cargo install --locked cargo-generate-rpm` once:

```bash
cargo generate-rpm --target x86_64-unknown-linux-gnu   # target/x86_64-unknown-linux-gnu/generate-rpm/
```

Interface documentation: [Slint](https://docs.slint.dev/latest/docs/slint/) · [Slint for Rust](https://docs.slint.dev/latest/docs/rust/slint/).
