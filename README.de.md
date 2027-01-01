# CursorFlux · Native Rust-Anwendung

[English](README.md) · [Русский](README.ru.md) · **Deutsch** · [Українська](README.uk.md) · [Español](README.es.md)

Passe alle 17 Mauszeiger unter Windows 10 und 11 x64 an. Wähle ein Design oder importiere ein eigenes Paket. Teste Bewegung und Klicks in der Vorschau, bevor du die Änderungen übernimmst.

[Version 4.6.1 herunterladen](https://github.com/TeePock/CursorFlux/releases/download/v4.6.1/CursorFlux-4.6.1-rust-win-x64.zip) · [SHA-256](https://github.com/TeePock/CursorFlux/releases/download/v4.6.1/CursorFlux-4.6.1-rust-win-x64.zip.sha256) · [Versionshinweise](https://github.com/TeePock/CursorFlux/releases/tag/v4.6.1)

## Cursor-Editor · 4.6.1

Wähle eine der 17 Zeigerrollen und öffne **Editor**. Ziehe eine PNG-Datei ins Fenster oder beginne mit **New** auf einer leeren Fläche mit 64 × 64 Pixeln.

Ziehe ein GIF oder mehrere PNGs in den Editor. Mit **+ PNG** fügst du Bilder hinzu, mit **Strg + ← / →** änderst du die Reihenfolge. Stelle die Geschwindigkeit auf 25–400 % ein. Alle Bilder haben denselben Klickpunkt. Speichere bis zu 360 Bilder als Paket oder exportiere die Animation als **ANI**.

[![Pixelraster, Zeichenwerkzeuge und Vorschau auf hellem und dunklem Hintergrund](docs/screenshots/en-animation.png)](docs/screenshots/en-animation.png)

Mit **Fill** und einem Rechtsklick entfernst du einen einfarbigen Hintergrund. Wähle **Hotspot** und klicke auf den gewünschten Pixel. Prüfe die Vorschau und wähle **Save as new pack → Apply**. Das Original bleibt erhalten.

Exportiere als PNG oder als CUR mit 32, 48 und 64 Pixeln. Für den PNG-Import gelten maximal 32 MB und 25 Megapixel.

## 10 neue animierte Mauszeiger

[![PRISM, FOCUS, RIBBON, GLIDER, PIXEL, SALEM, KOI, SLIME, DART und NOVA in Bewegung und beim Klicken](docs/screenshots/motion.gif)](docs/screenshots/motion.gif)

Ab **4.5.1** bleibt die bisherige Spur bei schnellen Richtungswechseln an ihrem Platz. Beide Hälften von DART haben eine gemeinsame Spitze. Wähle **No trail**, um nur die Klickanimation zu behalten, und probiere sie mit **Test click** aus. [Einstellungen ansehen](docs/screenshots/en-dart-no-trail.png).

Unter **Motion** hat jeder neue Zeiger eine eigene Klickanimation. SALEM zeigt eine Pfote und NOVA lässt einen Stern aufleuchten. Du kannst einen Blitz, eine Welle oder Funken auswählen oder den Effekt ausschalten. Bei PIXEL ist ein kleiner Blitz voreingestellt. Wähle eine Dauer von 150 bis 650 ms und klicke auf **Test click**.

## 6 neue klassische Pfeile

Unter **Classic** änderst du den Pfeil. Für Text, Links und Größenänderungen bleiben die gewohnten Windows-Zeiger erhalten, sofern verfügbar. Spur und Klickanimation sind standardmäßig aus. Du kannst den Klickeffekt separat einschalten und bei EDGE und NOTCH die Akzentfarbe ändern.

[![PURE, INK, SLIM, SOFT, EDGE und NOTCH in 32, 48 und 64 Pixeln auf hellem und dunklem Hintergrund](docs/screenshots/classic.png)](docs/screenshots/classic.png)

<details>
<summary>Frühere Versionen</summary>

In **4.5.7** erscheinen die Versionshinweise in einem dunklen Fenster ohne Windows-Signalton. Mit Esc oder Enter schließt du das Fenster.

**4.5.6** sucht beim Start nach Updates. Mit **Settings → Enable auto-install** werden sie ohne Rückfrage installiert. Die Änderungen erscheinen nach dem Update und unter **Settings → What’s new**.

In **4.5.5** öffnet das Farbfeld die RGB-Palette. Mit der Pipette wählst du eine Farbe vom Bildschirm. Esc bricht die Auswahl ab. Bewege die Maus über **ⓘ** oder nutze die Tabulatortaste für Hilfetexte.

</details>

## Download und Start

1. Öffne [Releases](https://github.com/TeePock/CursorFlux/releases/latest).
2. Lade die Windows-x64-ZIP-Datei unter **Assets** herunter, nicht das Quellcodearchiv.
3. Entpacke sie in einen eigenen Ordner und starte `CursorFluxRust.exe`.

Für die normale Nutzung sind weder Installation, Rust, Cargo, .NET noch Administratorrechte erforderlich.

**Du nutzt bereits 4.5.7?** Klicke in der Titelleiste auf **Check for updates**.

## Die Oberfläche von CursorFlux

[![CursorFlux 4.5.1 mit NOVA und den Einstellungen für die Klickanimation](docs/screenshots/en-125.png)](docs/screenshots/en-125.png)

| ORBIT-Ring mit Klickimpuls | CUR- und ANI-Dateien für 17 Zeiger | Autostart und Skalierung |
| --- | --- | --- |
| [![ORBIT-Ring mit Klickimpuls](docs/screenshots/en-orbit.png)](docs/screenshots/en-orbit.png) | [![CUR- und ANI-Dateien für 17 Zeiger](docs/screenshots/en-import.png)](docs/screenshots/en-import.png) | [![Autostart und Skalierung](docs/screenshots/ensettings-125.png)](docs/screenshots/ensettings-125.png) |

## Funktionen

- Automatische Skalierung pro Monitor (4K/2K oder 100–200 %), ziehbare Scrollleiste und fünfsekündige Update-Meldung.
- **ION** — minimalistischer Zeiger mit weich ausblendender Spur ohne Leuchteffekt.
- **ORBIT** — reaktionsschneller Ring mit einstellbarer Trägheit, begrenztem Abstand und Klickpuls.
- Alle 17 Windows-Cursorrollen, animierte Ladeanzeige und Vorschau auf hellem und dunklem Hintergrund.
- Installierte Designs erkennen; CUR/ANI/ZIP und Ordner importieren.
- Farbe (HEX), Form, Größe, Dicke, Glättung und Bewegung einstellen.
- Unabhängiger Rendering-Thread für flüssige Effekte beim Verschieben des Fensters.
- Optionaler Autostart, dauerhafte Cursor-Auswahl und Wiederherstellung des ursprünglichen Cursors per Klick.

Bei aktivierter Speicherung bleiben statische Zeiger nach dem Beenden erhalten. Für Bewegungs- und Klickeffekte muss CursorFlux im Infobereich weiterlaufen. Beim Schließen des Fensters wird die Anwendung normalerweise dorthin minimiert.

## Aktualisierungen

Ab 4.4.0 lädt CursorFlux Updates mit curl ohne Git herunter und prüft die SHA-256-Prüfsumme von GitHub. Für den Wechsel von 4.3.0 ohne Git das Programm schließen und die neue ZIP-Datei entpacken.

## Kompilieren und testen

Windows x64, stabiles Rust (GNU-Ziel).

```powershell
cd Rust
cargo build --release --locked
cargo test --release --locked
```

`--self-test` prüft Cursor-Dateien, Katalog, Oberfläche und Rendering ohne Änderung des Systems. `--test-live` wendet ION, ORBIT, SALEM und EDGE vorübergehend an und stellt die 17 Einträge wieder her. Nicht parallel zu einer aktiven Instanz ausführen. `--restore` stellt den ursprünglichen Cursor nach dem Beenden wieder her.

Quellcode: [Rust/src](Rust/src). Die historische C#-Version liegt im Branch `legacy-csharp`. Die getaggten ZIP-Dateien und Prüfsummen in `Release/` dienen der integrierten Aktualisierung.
