# Design proposal — Move Mouse

Redesign boards, downloaded from the original design canvas
(<https://claude.ai/artifact/3Udkek2Y58YKq6VcNhd5JL>, private). They are the reference for the
interface implemented in `app-window.slint` and `ui/`.

| File | Contents | Status |
|---|---|---|
| `Main.dc.html` | Counter running (interactive) | Implemented |
| `Idle.dc.html` | Counter stopped | Implemented |
| `Notice.dc.html` | No permission on `/dev/uinput` | Implemented |
| `Settings.dc.html` | Full Settings view | Interval and Movement sections; the other "New" options do not exist in the code yet |
| `Compact.dc.html` | Compact mode and the tray menu | Not implemented |
| `Guide.dc.html` | Colors, type, and sizes | Tokens in `ui/theme.slint` |
| `canvas.json` | Board positions and titles on the canvas | — |

The `.dc.html` files depend on the canvas viewer (`support.js`, not included): opened on their own
in a browser they show the static layout, but not the `{{…}}` template parts of `Main.dc.html`.
