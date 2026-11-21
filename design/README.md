# Propuesta de diseño — Move Mouse

Tableros del rediseño, descargados del lienzo de diseño original
(<https://claude.ai/artifact/3Udkek2Y58YKq6VcNhd5JL>, privado). Son la referencia de la interfaz
implementada en `app-window.slint` y `ui/`.

| Archivo | Contenido | Estado |
|---|---|---|
| `Main.dc.html` | Contador en marcha (interactivo) | Implementado |
| `Reposo.dc.html` | Contador detenido | Implementado |
| `Aviso.dc.html` | Sin permiso en `/dev/uinput` | Implementado |
| `Ajustes.dc.html` | Vista completa de Ajustes | Secciones Intervalo y Movimiento; el resto de opciones «Nuevo» no existen aún en el código |
| `Compacto.dc.html` | Modo compacto y menú de la bandeja | No implementado |
| `Guia.dc.html` | Colores, tipografía y medidas | Tokens en `ui/theme.slint` |
| `canvas.json` | Posición y títulos de los tableros en el lienzo | — |

Los `.dc.html` dependen del visor del lienzo (`support.js`, no incluido): abiertos sueltos en el
navegador se ve el maquetado estático, pero no las partes con plantillas `{{…}}` de `Main.dc.html`.
