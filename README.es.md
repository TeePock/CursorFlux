# CursorFlux · Rust nativo

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Українська](README.uk.md) · **Español**

Personaliza los 17 punteros de Windows 10 y 11 x64. Elige un diseño o importa tu propio paquete. Prueba el movimiento y la reacción al clic en la vista previa antes de aplicar los cambios.

[Descargar 4.6.1](https://github.com/TeePock/CursorFlux/releases/download/v4.6.1/CursorFlux-4.6.1-rust-win-x64.zip) · [SHA-256](https://github.com/TeePock/CursorFlux/releases/download/v4.6.1/CursorFlux-4.6.1-rust-win-x64.zip.sha256) · [Novedades](https://github.com/TeePock/CursorFlux/releases/tag/v4.6.1)

## Editor de cursores · 4.6.1

Selecciona una de las 17 funciones del puntero y pulsa **Editor**. Arrastra un PNG a la ventana o pulsa **New** para dibujar en un lienzo vacío de 64 × 64 píxeles.

Arrastra un GIF o varios PNG al editor. Añade fotogramas con **+ PNG**, cambia el orden con **Ctrl + ← / →** y ajusta la velocidad del 25 al 400 %. Todos comparten el mismo punto de clic. Guarda hasta 360 fotogramas en un paquete o exporta la animación como **ANI**.

[![Cuadrícula, herramientas de dibujo y vistas previas sobre fondos claros y oscuros](docs/screenshots/en-animation.png)](docs/screenshots/en-animation.png)

Para quitar un fondo uniforme, selecciona **Fill** y haz clic derecho sobre el fondo. Con **Hotspot**, marca el píxel que registrará el clic. Revisa la vista previa y pulsa **Save as new pack → Apply**. El paquete original se conserva.

Exporta un PNG o un archivo CUR con imágenes de 32, 48 y 64 píxeles. Puedes importar PNG de hasta 32 MB y 25 megapíxeles.

## 10 nuevos punteros animados

[![PRISM, FOCUS, RIBBON, GLIDER, PIXEL, SALEM, KOI, SLIME, DART y NOVA en movimiento y al hacer clic](docs/screenshots/motion.gif)](docs/screenshots/motion.gif)

En **4.5.1**, la estela permanece en su sitio al cambiar de dirección y las dos mitades de DART comparten una misma punta. Elige **No trail** para mantener solo la animación del clic y pulsa **Test click** para probarla. [Ver los controles](docs/screenshots/en-dart-no-trail.png).

En **Motion**, cada puntero nuevo tiene su propia animación al hacer clic. SALEM muestra una patita y NOVA enciende una estrella. Puedes elegir un destello, una onda o chispas, o desactivar el efecto. PIXEL usa un pequeño destello de forma predeterminada. Ajusta la duración entre 150 y 650 ms y pulsa **Test click**.

## 6 nuevas flechas clásicas

En **Classic** puedes cambiar la flecha principal y mantener los punteros habituales de Windows para texto, enlaces y cambios de tamaño cuando estén disponibles. La estela y la animación de clic vienen desactivadas. Puedes activar solo el efecto de clic y cambiar el color de acento de EDGE y NOTCH.

[![PURE, INK, SLIM, SOFT, EDGE y NOTCH en 32, 48 y 64 píxeles sobre fondos claros y oscuros](docs/screenshots/classic.png)](docs/screenshots/classic.png)

<details>
<summary>Versiones anteriores</summary>

En **4.5.7**, las novedades aparecen en una ventana oscura sin el sonido de Windows. Pulsa Esc o Enter para cerrarla.

**4.5.6** busca actualizaciones al iniciar. Para instalarlas sin confirmación, activa **Settings → Enable auto-install**. Los cambios se muestran tras actualizar. Puedes volver a consultarlos en **Settings → What’s new**.

En **4.5.5**, pulsa el rectángulo de color para mezclar un tono o usa el cuentagotas para elegir un píxel de la pantalla. Esc cancela la selección. Pasa el ratón sobre **ⓘ** o usa Tab para ver la ayuda.

</details>

## Descargar y ejecutar

1. Abre [Releases](https://github.com/TeePock/CursorFlux/releases/latest).
2. Descarga el ZIP para Windows x64 en **Assets**, no el archivo de código fuente.
3. Extrae el ZIP en una carpeta propia y ejecuta `CursorFluxRust.exe`.

No se necesita instalador, Rust, Cargo, .NET ni permisos de administrador para el uso normal.

**¿Ya usas la versión 4.5.7?** Pulsa **Check for updates** en la barra superior.

## Interfaz de CursorFlux

[![CursorFlux 4.5.1 con NOVA y los controles de animación del clic](docs/screenshots/en-125.png)](docs/screenshots/en-125.png)

| Anillo ORBIT y pulso al hacer clic | Archivos CUR y ANI para 17 punteros | Inicio automático y escala |
| --- | --- | --- |
| [![Anillo ORBIT y pulso al hacer clic](docs/screenshots/en-orbit.png)](docs/screenshots/en-orbit.png) | [![Archivos CUR y ANI para 17 punteros](docs/screenshots/en-import.png)](docs/screenshots/en-import.png) | [![Inicio automático y escala](docs/screenshots/ensettings-125.png)](docs/screenshots/ensettings-125.png) |

## Funciones

- Escalado por monitor 4K/2K (automático o 100–200 %), barra de desplazamiento arrastrable y aviso de actualización de cinco segundos.
- **ION** — puntero minimalista con un rastro suave que se desvanece, sin brillo.
- **ORBIT** — anillo inercial de respuesta ajustable, distancia limitada y pulso al hacer clic.
- Los 17 estados de cursor de Windows, carga animada y vistas previas sobre fondos claros y oscuros.
- Detecta esquemas instalados e importa CUR/ANI/ZIP y carpetas.
- Ajustes de color HEX, forma, tamaño, grosor, suavizado y movimiento.
- Hilo de renderizado independiente para mantener la fluidez al mover la ventana.
- Inicio automático opcional, selección persistente y restauración del cursor original con un clic.

Si activas la opción de guardar la selección, los punteros estáticos se mantienen al salir. Para los efectos de movimiento y clic, deja CursorFlux en la bandeja del sistema. Al cerrar la ventana, la aplicación suele minimizarse allí.

## Actualizaciones

Desde 4.4.0, CursorFlux descarga actualizaciones con curl sin Git y verifica el SHA-256 de GitHub. Para actualizar desde 4.3.0 sin Git, cierra la aplicación y extrae el nuevo ZIP.

## Compilación y pruebas

Windows x64, Rust estable (objetivo GNU).

```powershell
cd Rust
cargo build --release --locked
cargo test --release --locked
```

`--self-test` comprueba cursores, catálogo, interfaz y renderizado sin cambiar el esquema del sistema. `--test-live` aplica temporalmente ION, ORBIT, SALEM y EDGE, y después restaura las 17 entradas de Windows. No lo ejecutes con otra instancia activa. `--restore` restaura el cursor original después de cerrar la aplicación.

Código: [Rust/src](Rust/src). La versión histórica en C# se conserva en la rama `legacy-csharp`. Los ZIP y sumas en `Release/` de cada etiqueta son utilizados por el actualizador.
