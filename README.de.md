# CursorFlux · Native Rust-Anwendung

[English](README.md) · [Русский](README.ru.md) · **Deutsch** · [Українська](README.uk.md) · [Español](README.es.md)

Passe alle 17 Windows-Mauszeiger an. Wähle Farbe und Form und teste eine verblassende Spur oder einen Ring, der der Maus folgt. CursorFlux läuft unter Windows 10 und 11 x64 ohne .NET.

[![Testversion CursorFlux 4.4.0 mit ION-Spur, Zeigerbibliothek und Bewegungseinstellungen](docs/screenshots/en-125.png)](docs/screenshots/en-125.png)

> Testversion **4.4.0** mit ZIP-Export, Tastatursteuerung und englischer Oberfläche. Die folgenden Downloads beziehen sich auf die öffentliche Version 4.3.0.

## Download und Start

1. Öffne [Releases](https://github.com/TeePock/CursorFlux/releases/latest).
2. Lade die Windows-x64-ZIP-Datei unter **Assets** herunter, nicht das Quellcodearchiv.
3. Entpacke sie in einen eigenen Ordner und starte `CursorFluxRust.exe`.

[Version 4.3.0 herunterladen](https://github.com/TeePock/CursorFlux/releases/download/v4.3.0/CursorFlux-4.3.0-rust-win-x64.zip) · [SHA-256](https://github.com/TeePock/CursorFlux/releases/download/v4.3.0/CursorFlux-4.3.0-rust-win-x64.zip.sha256)

Für die normale Nutzung sind weder Installation, Rust, Cargo, .NET noch Administratorrechte erforderlich. Die Programmoberfläche von 4.3.0 ist derzeit auf Russisch.

| ORBIT-Ring mit Klickimpuls | CUR- und ANI-Dateien für 17 Zeiger | Autostart und Skalierung |
| --- | --- | --- |
| [![ORBIT-Ring mit Klickimpuls](docs/screenshots/orbit.png)](docs/screenshots/orbit.png) | [![CUR- und ANI-Dateien für 17 Zeiger](docs/screenshots/import.png)](docs/screenshots/import.png) | [![Autostart und Skalierung](docs/screenshots/ensettings-125.png)](docs/screenshots/ensettings-125.png) |

## Funktionen

- Automatische Skalierung pro Monitor (4K/2K oder 100–200 %), ziehbare Scrollleiste und fünfsekündige Update-Meldung.
- **ION:** minimalistischer Zeiger mit weich ausblendender Spur ohne Leuchteffekt.
- **ORBIT:** reaktionsschneller Ring mit einstellbarer Trägheit, begrenztem Abstand und Klickpuls.
- Alle 17 Windows-Cursorrollen, animierte Ladeanzeige und Vorschau auf hellem und dunklem Hintergrund.
- Installierte Designs erkennen; CUR/ANI/ZIP und Ordner importieren.
- Farbe (HEX), Form, Größe, Dicke, Glättung und Bewegung einstellen.
- Unabhängiger Rendering-Thread für flüssige Effekte beim Verschieben des Fensters.
- Optionaler Autostart, dauerhafte Cursor-Auswahl und Wiederherstellung des ursprünglichen Cursors per Klick.

Bei aktivierter dauerhafter Auswahl bleiben statische Cursorformen nach dem Beenden erhalten. Die Bewegungseffekte benötigen eine laufende Anwendung. Das Schließen des Fensters minimiert sie normalerweise in den Infobereich.

## Aktualisierungen

Die Schaltfläche oben prüft neue stabile Versionen. Der aktuelle Updater benötigt Git for Windows; das öffentliche Repository ist ohne GitHub-Anmeldung herunterladbar. Die SHA-256-Prüfung und eine EXE-Sicherung erfolgen vor dem Austausch. Einstellungen und importierte Pakete bleiben erhalten. Ein manueller ZIP-Download ist ebenfalls möglich.

## Kompilieren und testen

Windows x64, stabiles Rust (GNU-Ziel).

```powershell
cd Rust
cargo build --release --locked
cargo test --release --locked
```

`--self-test` prüft Cursor-Dateien, Katalog, Oberfläche und Rendering ohne Änderung des Systems. `--test-live` wendet ION/ORBIT vorübergehend an und stellt die 17 Einträge wieder her; nicht parallel zu einer aktiven Instanz ausführen. `--restore` stellt den ursprünglichen Cursor nach dem Beenden wieder her.

Quellcode: [Rust/src](Rust/src). Die historische C#-Version liegt im Branch `legacy-csharp`. Die getaggten ZIP-Dateien und Prüfsummen in `Release/` dienen der integrierten Aktualisierung.
