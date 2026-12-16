# Move Mouse

Move Mouse is a desktop app built with Rust and [Slint](https://slint.dev/) that moves your mouse pointer at regular intervals.

- Set the interval from 1 second to 1 hour and the movement distance from 1 to 20 pixels.
- Skip movements while you're active when the desktop supports idle detection.
- Optionally return the pointer to its starting position after each movement.
- See the countdown, movement count, and time of the last movement. Settings are saved automatically.

![Move Mouse main window showing a stopped 30-second countdown and the Start button](./docs/screenshot.png)

Move Mouse is available under the [MIT License](./LICENSE). The bundled Inter font uses the [SIL Open Font License 1.1](./assets/fonts/OFL.txt).

## Development

### Prerequisites

- **Rust:** [Rust 1.95 or newer](https://rustup.rs/).
- **Linux:** A C compiler, `pkg-config`, and Fontconfig development headers. On Fedora, run `sudo dnf install gcc pkgconf-pkg-config fontconfig-devel`. On Debian or Ubuntu, run `sudo apt install build-essential pkg-config libfontconfig-dev`.
- **Windows:** For the MSVC Rust toolchain, select the **Desktop development with C++** workload and the Windows SDK in [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
- **macOS:** Use Xcode or install the standalone Command Line Tools with `xcode-select --install`. To move the pointer, allow Move Mouse under **System Settings → Privacy & Security → Accessibility**.
- **Commit tooling:** Node.js 24 or newer and the pnpm version declared in [`package.json`](./package.json). Run `pnpm install` to set up the commit tooling and hooks.

On Linux, pointer movement on Wayland requires access to `/dev/uinput`. A native X11 session can fall back to XTEST.

The RPM and Debian packages install a udev rule that grants access to the active local session on systems using `systemd-logind`. When running from source or using the Flatpak, install the [udev rule](./packaging/linux/70-move-mouse-uinput.rules) on the host if access is missing. Run these commands from the repository root.

```bash
# If /dev/uinput is missing, load the module first.
sudo modprobe uinput
sudo install -m 644 packaging/linux/70-move-mouse-uinput.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput
```

If the permission still hasn't taken effect, sign out and back in. Run Move Mouse as your regular desktop user.

### Run and build locally

Run these commands from the repository root. Launching the app requires a graphical session.

```sh
cargo run             # Run the debug build
cargo build --release # Build the release executable
cargo run --release   # Run the release build
```

The release executable is `target/release/move-mouse` (`target/release/move-mouse.exe` on Windows). It includes the interface, icons, and fonts.

On Linux, `cargo portable` builds an x86-64 executable for glibc 2.31 or newer at `target/x86_64-unknown-linux-gnu/release/move-mouse`. Install Zig 0.14.1 (the version CI uses) and run `cargo install --locked cargo-zigbuild` before using the alias.

### Useful commands

Run the same checks as [CI](./.github/workflows/ci.yml) from the repository root.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

The default test suite runs without a graphical session and leaves the pointer in place.

- `cargo fmt` applies Rust formatting.
- `cargo test -- --ignored` runs the desktop idle check and, on Linux, the `/dev/uinput` check. Run it in a graphical session with access to the device on Linux. The checks leave the pointer in place.
- `pnpm commit` opens the Conventional Commits prompts after you stage your changes.
