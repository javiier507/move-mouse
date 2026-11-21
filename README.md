# Move Mouse — Slint + Rust

Aplicación de escritorio para mover el mouse del **sistema operativo**, con una interfaz en español. Es la versión en Rust de `../move-mouse` (Slint + Python): mismo comportamiento y misma interfaz, en un único ejecutable sin intérprete.

- **30 segundos por defecto**, ajustables de **1 a 3600 segundos**.
- Inicio y detención con un botón; nunca comienza a mover el puntero al abrir.
- Cuenta regresiva dentro de un anillo de progreso, estado, contador y hora del último movimiento.
- Accesos rápidos a 15 s, 30 s, 1 min y 2 min.
- Los ajustes se guardan automáticamente para la próxima sesión.
- Desplazamientos relativos pequeños, sin clics: `(+d, +⌈d/2⌉)` con una distancia `d` de 1 a 20 px (8 por defecto). La distancia visible puede variar según la aceleración del sistema.
- Por defecto, el puntero vuelve al punto de origen en el mismo movimiento, y no se mueve si estás usando el equipo.
- Cambiar el intervalo reinicia la cuenta. Detener cancela el movimiento pendiente; iniciar comienza una cuenta completa.
- Cerrar la ventana detiene el ciclo y libera el dispositivo. No queda un servicio en segundo plano.

## Interfaz

- **Contador** (vista principal, siempre al abrir): anillo de progreso con el estado y la cuenta regresiva (`mm:ss`, o `h:mm:ss` desde una hora), la píldora **Cada 30 s ▾**, que se despliega en los accesos rápidos (**Más…** abre Ajustes), los movimientos realizados y el botón **Iniciar/Detener**. Si no hay acceso al dispositivo, muestra un aviso con el motivo y el botón **Reintentar**; **Ver instrucciones** despliega en el propio aviso los pasos para dar acceso (en Linux, la regla udev lista para copiar).
- **Ajustes** (botón del engranaje; se vuelve con la flecha o con Esc): una franja con el ciclo en vivo y su botón Detener/Iniciar, la sección **Intervalo** con los accesos rápidos y un campo personalizado de 1 a 3600 segundos, y la sección **Movimiento** (ver abajo). Las secciones son reutilizables y están dentro de un área con desplazamiento vertical, para incorporar más parámetros sin agrandar la ventana.

Abrir o cerrar Ajustes no pausa ni reinicia el ciclo. Cambiar el intervalo sí reinicia la cuenta; las opciones de Movimiento se aplican sin reiniciarla.

### Movimiento

- **Solo si estoy inactivo** (activado): al vencer la cuenta, si hubo entrada del usuario durante el intervalo, el movimiento se omite, no se cuenta y la cuenta vuelve a empezar. El contador muestra «Omitido: estabas usando el equipo» y la franja de Ajustes «Último omitido por uso» hasta el siguiente movimiento; también queda en el log. Usar la propia ventana (por ejemplo, mover el deslizador) cuenta como actividad: para probarlo, no toques el mouse durante un intervalo completo. El propio movimiento reinicia la inactividad del sistema, por eso el umbral es el intervalo (con 1 s de margen). Si el sistema no informa de la inactividad, la opción aparece desactivada con «No disponible en este escritorio» y se mueve siempre.
- **Distancia** (8 px): de 1 («Sutil») a 20 px («Visible»). Se guarda al soltar el deslizador; también con ←/→, Inicio y Fin.
- **Volver al punto de origen** (activado): ida y, unos 250 ms después, vuelta, de modo que el puntero no se desplaza. La pausa hace falta para que el movimiento se vea; si se detiene o se cierra la aplicación entre la ida y la vuelta, la vuelta se completa en ese momento. Desactivado, alterna ida en un ciclo y vuelta en el siguiente. La vuelta siempre deshace el desplazamiento exacto acumulado, aunque cambies la distancia o el modo entre medias.

La inactividad se consulta sólo al vencer cada plazo:

| Sistema | Método |
|---|---|
| Linux, GNOME (también Wayland) | D-Bus `org.gnome.Mutter.IdleMonitor.GetIdletime` (zbus) |
| Linux, KDE Plasma | D-Bus `org.freedesktop.ScreenSaver.GetSessionIdleTime` (zbus) |
| Linux, X11 | Extensión MIT-SCREEN-SAVER (x11rb) |
| Windows | `GetLastInputInfo` |
| macOS | `CGEventSourceSecondsSinceLastEventType` |

La interfaz usa la fuente [Inter](https://rsms.me/inter/), incluida en `assets/fonts/` bajo la licencia SIL Open Font License 1.1 (`assets/fonts/OFL.txt`).

## Compilación y ejecución

Necesita [Rust](https://rustup.rs/) estable (probado con 1.99) y, en Linux, las bibliotecas de desarrollo habituales de una sesión gráfica (xkbcommon, Fontconfig, Wayland/X11).

```bash
cd /mnt/DevLinux/Personal/Tests/move-mouse-rust
cargo run                 # depuración
cargo build --release     # ejecutable optimizado
./target/release/move-mouse
```

El ejecutable de `target/release/` es un único archivo autocontenido: la interfaz `.slint`, los iconos y las fuentes se compilan dentro de él (`build.rs`). Se distribuye tal cual; no hace falta copiar nada más. El perfil `release` está optimizado para tamaño (`opt-level = "s"`, LTO, `strip`).

Rust no compila de forma cruzada sin más: el ejecutable de Windows se genera en Windows y el de macOS en macOS, con el mismo `cargo build --release`.

### Ejecutable portable para Linux

Un binario de Linux sólo arranca en sistemas con una glibc igual o más nueva que la del equipo donde se compiló. Compilado en Fedora 44 con `cargo build --release`, exige glibc 2.43 y no arranca, por ejemplo, en Ubuntu 24.04 ni en Debian 13. Para distribuirlo, compílalo contra glibc 2.31 con [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild):

```bash
cargo install --locked cargo-zigbuild   # una sola vez
python3 -m pip install --user ziglang   # una sola vez (o instala zig con el gestor de paquetes)
cargo portable
```

`cargo portable` es un alias definido en `.cargo/config.toml`. El resultado, `target/x86_64-unknown-linux-gnu/release/move-mouse`, es igual al de `cargo build --release`, pero funciona con glibc 2.31 o posterior (Ubuntu 20.04, Debian 11, Fedora 32 y siguientes). Es un único archivo que se envía tal cual; el equipo de destino sólo necesita un escritorio Wayland o X11 con fontconfig, que cualquier distribución de escritorio trae, y el permiso de `/dev/uinput` (ver más abajo).

### Renderizado

Se compila sólo el renderizador por software de Slint (`renderer-software`): para una ventana pequeña como esta basta, el ejecutable es más pequeño y no carga los controladores OpenGL, lo que deja el consumo de memoria en unos 25 MB (frente a ~95 MB con el renderizador OpenGL). Para cambiarlo, añade `renderer-femtovg` a las features de `slint` en `Cargo.toml`.

## Compatibilidad y permisos

### Linux: Wayland y X11

Se utiliza **uinput**, la API de dispositivos virtuales de Linux (crate `evdev`). Funciona en GNOME/Wayland sin intentar controlar el puntero a través de XWayland. En X11 nativo, si uinput no está disponible, se intenta la extensión XTEST (`x11rb`).

La aplicación necesita permiso de lectura y escritura en `/dev/uinput`. Si no existe el dispositivo, un administrador puede cargar el módulo con `sudo modprobe uinput`. Si existe pero falta acceso, una opción para un escritorio local con systemd/logind es instalar esta regla en `/etc/udev/rules.d/70-move-mouse-uinput.rules`:

```udev
SUBSYSTEM=="misc", KERNEL=="uinput", TAG+="uaccess", OPTIONS+="static_node=uinput"
```

Después de instalarla, recargar las reglas y reiniciar la sesión o el equipo para aplicar los permisos. Un administrador puede recargarlas con:

```bash
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput
```

**Importante:** el acceso a uinput permite crear dispositivos de entrada virtuales, no sólo mover el puntero. Concédelo únicamente a usuarios locales de confianza y según la política del equipo. No uses `chmod 666` ni ejecutes la aplicación con `sudo`. Si faltan permisos, la ventana muestra el aviso con las instrucciones y el ciclo no arranca.

### Windows y macOS

Se usa el crate `enigo` con movimiento relativo. En macOS hay que autorizar la aplicación en **Ajustes del Sistema → Privacidad y seguridad → Accesibilidad**. Como en la versión anterior, las esquinas de la pantalla principal actúan como freno de emergencia: si el puntero está en una esquina, el siguiente movimiento falla y el ciclo se detiene.

La ejecución real se ha comprobado en Linux; en Windows y macOS el código compila (`cargo clippy --target …`), pero falta validarlo en esos sistemas.

## Configuración

Se guardan el intervalo y las opciones de Movimiento (`interval`, `idle_only`, `distance`, `return_to_origin`), nunca el estado de ejecución. Las rutas y el formato son los mismos que los de la versión en Python, así que la configuración existente se conserva:

- Linux: `$XDG_CONFIG_HOME/move-mouse/settings.json` o `~/.config/move-mouse/settings.json`.
- macOS: `~/Library/Application Support/move-mouse/settings.json`.
- Windows: `%APPDATA%\move-mouse\settings.json`.

Si el archivo falta o está dañado, se usan los valores por defecto; un campo inválido sólo restablece ese campo. Los archivos antiguos con sólo `interval` siguen siendo válidos. El guardado es atómico; si falla, el ajuste sigue aplicado en la sesión y la interfaz avisa.

## Pruebas

```bash
cargo test
```

Las pruebas no mueven el puntero ni abren ventanas: simulan el reloj, el dispositivo y la inactividad, y la interfaz se prueba con el backend de pruebas de Slint (no necesita sesión gráfica). Cubren la periodicidad, los límites, inicio/detención, cambios en marcha, suspensión, errores del dispositivo, las opciones de Movimiento (omisión por actividad, distancia, vuelta al origen sin deriva), la elección del método de inactividad y del dispositivo según la sesión, la persistencia, y el estado de la ventana (siempre abre en el contador, el ciclo continúa al entrar y salir de Ajustes, error y reintento).

Dos pruebas usan el sistema real y están marcadas como ignoradas; tampoco mueven el puntero:

```bash
cargo test -- --ignored   # crea y libera el dispositivo uinput; consulta la inactividad del escritorio
```

## Estructura

| Archivo | Función |
|---|---|
| `src/main.rs` | Punto de entrada. |
| `src/ui.rs` | Ventana Slint: vuelca el estado, conecta los callbacks y el temporizador de 100 ms. |
| `src/app.rs` | Estado de la aplicación (independiente de Slint) y textos de ayuda de permisos. |
| `src/cycle.rs` | Ciclo con reloj monotónico; evita ráfagas tras una suspensión. |
| `src/mouse/` | Dispositivo uinput, alternativa X11 (XTEST) y backend enigo. |
| `src/idle/` | Tiempo de inactividad del usuario según el sistema. |
| `src/settings.rs` | Lectura y escritura de preferencias. |
| `src/format.rs` | Textos de la cuenta y del intervalo. |
| `src/session.rs` | Detección de sesión Wayland/X11. |
| `build.rs` | Compila la interfaz `.slint` con el estilo `fluent-light`. |
| `app-window.slint` | Ventana, fuente y navegación entre el contador y Ajustes. |
| `ui/theme.slint` | Colores, radios y alturas del diseño. |
| `ui/counter-page.slint` | Vista principal: anillo, cuenta, intervalo rápido, estadísticas y aviso de error con instrucciones. |
| `ui/settings-page.slint` | Ajustes: ciclo en vivo y secciones con desplazamiento vertical. |
| `ui/settings-section.slint` | Contenedor reutilizable para grupos de parámetros y fila con interruptor. |
| `ui/toggle-switch.slint`, `ui/range-slider.slint` | Interruptor y deslizador de enteros. |
| `ui/progress-ring.slint` | Anillo de progreso (continuo o punteado). |
| `ui/countdown-text.slint` | Cuenta con dígitos de ancho fijo. |
| `ui/segmented-control.slint`, `ui/interval-stepper.slint` | Selector segmentado y campo numérico con − / +. |
| `ui/action-button.slint`, `ui/icon-button.slint`, `ui/status-chip.slint` | Botones y chip de estado con soporte de teclado y accesibilidad. |
| `assets/` | Icono, iconos SVG de la interfaz y fuente Inter. |
| `slint-project.json` | Archivo principal y edición del lenguaje Slint (para el editor). |
| `design/` | Tableros de la propuesta de diseño (referencia de la interfaz). |
| `tests/ui.rs` | Pruebas de la ventana con el backend de pruebas de Slint. |

El temporizador de Slint revisa el ciclo cada 100 ms; no hay esperas ni bucles bloqueantes en la interfaz. No se garantiza impedir la suspensión, el bloqueo de pantalla o el cambio de estado de otras aplicaciones: esas políticas dependen del sistema.

Documentación: [Slint](https://docs.slint.dev/latest/docs/slint/) · [Slint para Rust](https://docs.slint.dev/latest/docs/rust/slint/).
