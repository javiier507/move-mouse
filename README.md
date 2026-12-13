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

- Moving the pointer requires read and write access to `/dev/uinput`. The RPM and Debian packages install the rule below in `/usr/lib/udev/rules.d/` and reload udev, so they need none of these steps. The Flatpak package cannot install host udev rules: after installing the Flatpak, install the same rule on the host (the bundle also ships it under `/app/share/move-mouse/`). Otherwise, if the device does not exist: `sudo modprobe uinput`. If it exists but access is missing, on a local systemd desktop install this rule (also in `packaging/linux/`) as `/etc/udev/rules.d/70-move-mouse-uinput.rules`:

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

- Git hooks need [Node.js](https://nodejs.org/) 24 or newer and pnpm 12. The pnpm version is `packageManager` in `package.json`. With Corepack: `corepack enable`. The hooks run Commitlint on the commit message and `cargo fmt` on staged Rust files.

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
pnpm commit                        # Commitizen prompts; stage the changes first
cargo build --release              # target/release/move-mouse (move-mouse.exe on Windows)
cargo portable                     # Linux, compatible with glibc 2.31 or newer
```

Pull requests and pushes to `master` run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked`.

`cargo build --release` produces a single executable: the interface, icons, and fonts are compiled into it.

`cargo portable` is an alias in `.cargo/config.toml`. A `cargo build --release` binary requires a glibc at least as new as the one on the build machine; the alias builds against glibc 2.31 (Ubuntu 20.04, Debian 11, Fedora 32, and later). The result is `target/x86_64-unknown-linux-gnu/release/move-mouse`. Once:

```bash
cargo install --locked cargo-zigbuild
python3 -m pip install --user ziglang    # or the zig package from your distribution
```

The Windows executable is built on Windows and the macOS executable on macOS, with `cargo build --release`. On Windows the result is `target\release\move-mouse.exe`; the release build opens no console window. The executable icon is embedded from `assets/icons/move-mouse.ico`.

## Application icon

The application icon is the header badge: a 32x32 tile, corner radius 9, filled with the accent color `#147D70`, and `assets/mouse.svg` drawn at 18x18 in the center. That glyph is a square vector, so the icon is rasterized from it.

- The window icon is `assets/app-icon.svg`, set on the Slint window. On Wayland the compositor uses the desktop entry instead, so the application id is `move-mouse` (the name of `packaging/linux/move-mouse.desktop`). Inside Flatpak the desktop entry is renamed to `io.github.javiier507.MoveMouse`, and the binary sets that id when `FLATPAK_ID` is present.
- Windows embeds `assets/icons/move-mouse.ico` in the executable during the build.
- The RPM and Debian packages install the hicolor PNGs and the scalable SVG under the name `move-mouse`. The Flatpak renames those icons to the Flatpak application id.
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

## Commits

Messages follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/). Commitlint rejects a malformed message in the `commit-msg` hook. `pnpm commit` opens the Commitizen prompts after the changes are staged. While the version is `0.x.y`, `fix` and `feat` bump the patch version and a breaking change bumps the minor version (`bump-patch-for-minor-pre-major` and `bump-minor-pre-major` in `release-please-config.json`). Reaching `1.0.0` takes an explicit version in that config. `docs`, `test`, `ci`, `build`, and `chore` do not produce a release.

## Release builds

[release-please](https://github.com/googleapis/release-please) opens a release pull request from those commits on `master`. Merging it updates `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md`, tags the version, and creates the GitHub Release. `bootstrap-sha` in `release-please-config.json` is the commit before this tooling. On the first run, release-please ignores older commits, so the features already in `0.1.0` stay at `0.1.0`. After the first release pull request merges, that key is unused and can be removed.

The [Build](./.github/workflows/build.yml) workflow still runs on demand: Actions → Build → Run workflow, or `gh workflow run build.yml`. It attaches the artifacts to that run. When release-please creates a release, the [Release](./.github/workflows/release.yml) workflow calls the same build and that build uploads the artifacts to the GitHub Release. A release created with the default `GITHUB_TOKEN` does not start another workflow, which is why the upload is part of this call. To attach a rebuild to an existing release, run Build and set the `tag_name` input.

- `move-mouse-windows-x86_64`: `move-mouse.exe`.
- `move-mouse-linux-x86_64-rpm`: an RPM for Fedora and RHEL-like distributions. It installs the binary in `/usr/bin`, a desktop entry, the icon, and the `/dev/uinput` udev rule.
- `move-mouse-linux-x86_64-deb`: a Debian package for Ubuntu, built from the same portable binary as the tarball. It installs the binary in `/usr/bin`, a desktop entry, the icon, and the `/dev/uinput` udev rule. `dpkg-shlibdeps` records the libraries that binary links, and the package also depends on the Wayland and X11 libraries it loads at run time. Install with `sudo apt install ./move-mouse_<version>-1_amd64.deb`.
- `move-mouse-linux-x86_64-tar`: the portable Linux binary (glibc 2.31 or newer), the udev rule, and `share/` with the desktop entry and hicolor icons, for other distributions. Copy `share/` to `/usr/share` to register the launcher icon.
- `move-mouse-linux-x86_64-flatpak`: a Flatpak bundle (`io.github.javiier507.MoveMouse`) built from `packaging/linux/io.github.javiier507.MoveMouse.yml`. Install with `flatpak install move-mouse-linux-x86_64.flatpak`. It requests `--device=all` so `/dev/uinput` is visible; the host udev rule is still required (see Prerequisites). The AppStream metainfo substitutes `__VERSION__` from `Cargo.toml` at build time, like the macOS `Info.plist`.
- `move-mouse-<version>-macos-<arch>`: a zip of `Move Mouse.app`. The GitHub-hosted macOS runner is Apple Silicon, so the archive name ends in `macos-aarch64`. `packaging/macos/bundle-app.sh` reads the version from `Cargo.toml` and substitutes the `__VERSION__` placeholder in `packaging/macos/Info.plist`. The desktop entry has no version. The RPM and Debian package versions come from `Cargo.toml` as well. None of those files store their own copy of the version, so release-please has no `extra-files` for them.
- `SHA256SUMS`: SHA-256 checksums of every other file on the GitHub Release. Check a download with `sha256sum -c SHA256SUMS`.

To build the Flatpak locally (Freedesktop Platform/SDK 26.08 and the `rust-stable` SDK extension):

```bash
flatpak remote-add --if-not-exists --user flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user -y flathub \
  org.freedesktop.Platform//26.08 \
  org.freedesktop.Sdk//26.08 \
  org.freedesktop.Sdk.Extension.rust-stable//26.08
flatpak-builder --user --install --force-clean build-dir \
  packaging/linux/io.github.javiier507.MoveMouse.yml
```

The RPM and the Debian package are built locally after `cargo portable`. Install `cargo-generate-rpm` once with `cargo install --locked cargo-generate-rpm`. The `.deb` also needs `dpkg-dev` (`dpkg-deb` and `dpkg-shlibdeps`).

```bash
cargo generate-rpm --target x86_64-unknown-linux-gnu   # target/x86_64-unknown-linux-gnu/generate-rpm/
packaging/linux/package-deb.sh                         # dist/move-mouse_<version>-1_amd64.deb
```

Interface documentation: [Slint](https://docs.slint.dev/latest/docs/slint/) · [Slint for Rust](https://docs.slint.dev/latest/docs/rust/slint/).
