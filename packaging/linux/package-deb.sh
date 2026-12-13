#!/bin/sh
# Package the portable Linux binary as a Debian package for Ubuntu.
# Run it after `cargo portable`. The binary argument defaults to that zigbuild output.
set -eu
cd "$(dirname "$0")/../.."

binary="${1:-target/x86_64-unknown-linux-gnu/release/move-mouse}"
if [ ! -f "$binary" ]; then
    echo "Missing $binary. Run cargo portable first." >&2
    exit 1
fi

if ! command -v dpkg-deb >/dev/null 2>&1 || ! command -v dpkg-shlibdeps >/dev/null 2>&1; then
    echo "package-deb.sh needs dpkg-deb and dpkg-shlibdeps (the dpkg-dev package)." >&2
    exit 1
fi

version=$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)
if [ -z "$version" ]; then
    echo "Could not read the version from Cargo.toml." >&2
    exit 1
fi

deb_version="${version}-1"
arch=amd64
name="move-mouse_${deb_version}_${arch}"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
pkg="${stage}/${name}"

install -d \
    "$pkg/DEBIAN" \
    "$pkg/usr/bin" \
    "$pkg/usr/lib/udev/rules.d" \
    "$pkg/usr/share/applications" \
    "$pkg/usr/share/doc/move-mouse"

install -m755 "$binary" "$pkg/usr/bin/move-mouse"
install -m644 packaging/linux/70-move-mouse-uinput.rules \
    "$pkg/usr/lib/udev/rules.d/70-move-mouse-uinput.rules"
install -m644 packaging/linux/move-mouse.desktop \
    "$pkg/usr/share/applications/move-mouse.desktop"
install -Dm644 assets/icons/hicolor/scalable/apps/move-mouse.svg \
    "$pkg/usr/share/icons/hicolor/scalable/apps/move-mouse.svg"
for size in 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512; do
    install -Dm644 "assets/icons/hicolor/${size}/apps/move-mouse.png" \
        "$pkg/usr/share/icons/hicolor/${size}/apps/move-mouse.png"
done
install -m644 LICENSE "$pkg/usr/share/doc/move-mouse/copyright"
install -m644 assets/fonts/OFL.txt "$pkg/usr/share/doc/move-mouse/OFL.txt"
install -m755 packaging/linux/deb/postinst "$pkg/DEBIAN/postinst"
install -m755 packaging/linux/deb/postrm "$pkg/DEBIAN/postrm"

# libc, libgcc_s, and fontconfig are linked. Wayland and X11 are dlopen'd,
# so dpkg-shlibdeps does not see them; they are appended below.
# dpkg-shlibdeps reads ./debian/control for the package name. The real control
# file is written after the dependency line is known.
mkdir -p "${stage}/debian"
cat > "${stage}/debian/control" <<EOF
Source: move-mouse
Package: move-mouse
Architecture: ${arch}
EOF
if ! (
    cd "$stage"
    dpkg-shlibdeps -O "${pkg}/usr/bin/move-mouse" >shlibdeps.out 2>shlibdeps.err
); then
    echo "dpkg-shlibdeps failed." >&2
    cat "${stage}/shlibdeps.err" >&2
    exit 1
fi
if [ -s "${stage}/shlibdeps.err" ]; then
    cat "${stage}/shlibdeps.err" >&2
fi
shlib_depends=$(sed -n 's/^shlibs:Depends=//p' "${stage}/shlibdeps.out")
if [ -z "$shlib_depends" ]; then
    echo "dpkg-shlibdeps did not report shared library dependencies." >&2
    exit 1
fi
runtime_depends="libwayland-client0, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0"
depends="${shlib_depends}, ${runtime_depends}"

installed_size=$(du -sk --exclude=DEBIAN "$pkg" | awk '{ print $1 }')

cat > "$pkg/DEBIAN/control" <<EOF
Package: move-mouse
Version: ${deb_version}
Section: utils
Priority: optional
Architecture: ${arch}
Maintainer: Carlos Javier <8405694+javiier507@users.noreply.github.com>
Installed-Size: ${installed_size}
Depends: ${depends}
Homepage: https://github.com/javiier507/move-mouse
Description: Desktop application that moves the operating-system pointer
 Move Mouse moves the pointer on a timer so the session stays active.
 It can wait until the user is idle, move a short distance, and optionally
 return to the original position.
EOF

(
    cd "$pkg"
    find usr -type f -print0 | sort -z | xargs -0 -r md5sum
) > "$pkg/DEBIAN/md5sums"
chmod 644 "$pkg/DEBIAN/control" "$pkg/DEBIAN/md5sums"

mkdir -p dist
dpkg-deb --root-owner-group --build "$pkg" "dist/${name}.deb"
echo "Wrote dist/${name}.deb"
