# CursorFlux · Rust nativo

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Українська](README.uk.md) · **Español**

Personaliza los 17 punteros de Windows. Elige la forma y el color y prueba una estela que se desvanece o un anillo que sigue al ratón. CursorFlux funciona en Windows 10 y 11 x64 sin .NET.

[![CursorFlux 4.4.0 con estela ION, biblioteca de punteros y controles de movimiento](docs/screenshots/en-125.png)](docs/screenshots/en-125.png)

> **CursorFlux 4.4.1** — En Ajustes, ahora puedes arrastrar la ventana desde cualquier espacio libre de la barra de título.

## Descargar y ejecutar

1. Abre [Releases](https://github.com/TeePock/CursorFlux/releases/latest).
2. Descarga el ZIP para Windows x64 en **Assets**, no el archivo de código fuente.
3. Extrae el ZIP en una carpeta propia y ejecuta `CursorFluxRust.exe`.

[Descargar 4.4.1](https://github.com/TeePock/CursorFlux/releases/download/v4.4.1/CursorFlux-4.4.1-rust-win-x64.zip) · [SHA-256](https://github.com/TeePock/CursorFlux/releases/download/v4.4.1/CursorFlux-4.4.1-rust-win-x64.zip.sha256)

No se necesita instalador, Rust, Cargo, .NET ni permisos de administrador para el uso normal.

| Anillo ORBIT y pulso al hacer clic | Archivos CUR y ANI para 17 punteros | Inicio automático y escala |
| --- | --- | --- |
| [![Anillo ORBIT y pulso al hacer clic](docs/screenshots/orbit.png)](docs/screenshots/orbit.png) | [![Archivos CUR y ANI para 17 punteros](docs/screenshots/import.png)](docs/screenshots/import.png) | [![Inicio automático y escala](docs/screenshots/ensettings-125.png)](docs/screenshots/ensettings-125.png) |

## Funciones

- Escalado por monitor 4K/2K (automático o 100–200 %), barra de desplazamiento arrastrable y aviso de actualización de cinco segundos.
- **ION:** puntero minimalista con un rastro suave que se desvanece, sin brillo.
- **ORBIT:** anillo inercial de respuesta ajustable, distancia limitada y pulso al hacer clic.
- Los 17 estados de cursor de Windows, carga animada y vistas previas sobre fondos claros y oscuros.
- Detecta esquemas instalados e importa CUR/ANI/ZIP y carpetas.
- Ajustes de color HEX, forma, tamaño, grosor, suavizado y movimiento.
- Hilo de renderizado independiente para mantener la fluidez al mover la ventana.
- Inicio automático opcional, selección persistente y restauración del cursor original con un clic.

Con la persistencia activada, las formas estáticas se conservan al cerrar la aplicación por completo. El rastro ION y el anillo ORBIT requieren que la aplicación siga ejecutándose. Cerrar la ventana normalmente la minimiza al área de notificación.

## Actualizaciones

Desde 4.4.0, CursorFlux descarga actualizaciones con curl sin Git y verifica el SHA-256 de GitHub. Para actualizar desde 4.3.0 sin Git, cierra la aplicación y extrae el nuevo ZIP.

## Compilación y pruebas

Windows x64, Rust estable (objetivo GNU).

```powershell
cd Rust
cargo build --release --locked
cargo test --release --locked
```

`--self-test` comprueba cursores, catálogo, interfaz y renderizado sin cambiar el esquema del sistema. `--test-live` aplica temporalmente ION/ORBIT y restaura las 17 entradas de Windows; no lo ejecutes con otra instancia activa. `--restore` restaura el cursor original después de cerrar la aplicación.

Código: [Rust/src](Rust/src). La versión histórica en C# se conserva en la rama `legacy-csharp`. Los ZIP y sumas en `Release/` de cada etiqueta son utilizados por el actualizador.
