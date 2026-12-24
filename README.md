# SolidDraw

2D-CAD für macOS, Windows und Linux auf Deutsch: Zeichnen, Bemaßen, Schraffieren, Layer, Blöcke, Symbolbibliothek,
parametrische Abhängigkeiten, Blätter mit Schriftfeld und Plotten als PDF, PNG oder SVG. Bedient
wird es über das Menüband oder die Befehlszeile (`LINIE`, `KREIS`, `STUTZEN`, auch `L`, `C`, `TR`).

SolidDraw ist die „2D-Konstruktion“ von SolidWork als eigene Anwendung. SolidWork enthält sie
weiterhin; die beiden Programme sind unabhängig und teilen keine Einstellungen. 3D-Modellierung
gibt es hier nicht: unter macOS übergibt „In SolidWork öffnen“ eine
Zeichnung an SolidWork.

## Installieren

Fertige Pakete stehen unter [Releases](https://github.com/DWI-INC/SolidDraw/releases/latest):

| System | Datei |
| --- | --- |
| macOS 11 oder neuer (Apple Silicon und Intel) | `…-macos.dmg` öffnen, SolidDraw auf „Applications“ ziehen |
| Windows 10/11 | `…-windows-x64-setup.exe` (für ARM-Geräte `arm64`) |
| Debian, Ubuntu, Mint | `sudo apt install ./soliddraw_…_amd64.deb` |
| Fedora, openSUSE | `sudo dnf install ./soliddraw-….x86_64.rpm` |
| andere Linux-Systeme | `…-x86_64.AppImage` ausführbar machen und starten |

Die Pakete sind nicht bei Apple oder Microsoft registriert. macOS: beim ersten Start abgelehnt?
*Systemeinstellungen ▸ Datenschutz & Sicherheit ▸ Dennoch öffnen*. Windows: im SmartScreen-Fenster
*Weitere Informationen ▸ Trotzdem ausführen*.

## Dateien

| Format | Öffnen | Speichern |
| --- | --- | --- |
| DXF | ja | ja |
| SVG | ja | Plot |
| DWG | mit LibreDWG (`brew install libredwg`) oder dem ODA File Converter | nein |
| PDF, PNG | nein | Plot |

## Bauen

```sh
cargo run --release          # starten
cargo test                   # Tests
./scripts/bundle.sh          # SolidDraw.app (macOS)
```

Die Installer baut GitHub Actions (`.github/workflows/release.yml`), sobald ein Tag wie `v1.0.0`
gepusht wird. Unter Linux braucht der Bau die Pakete, die dort aufgeführt sind.

## Aufbau

- `src/app` – Oberfläche: `shell.rs` (Fenster), `draft2d*.rs` (Zeichnung), `dlgkit.rs`, `ribbon.rs`
- `src/draft` – Verbindung zur Zeichen-Engine, deutsche Befehle, Blätter, Symbole
- `vendor/cadcraft` – Zeichen-Engine CADCraft (MIT oder Apache-2.0, siehe `NOTICE` dort)

Die Dateien `draft2d*.rs` und `src/draft` heißen wie in SolidWork, damit sich Korrekturen
zwischen den beiden übertragen lassen.

Bildschirmfotos: `SOLIDDRAW_DEMO=plan SOLIDDRAW_SHOT=bild.png SOLIDDRAW_EXIT=1 cargo run`
(Szenen siehe `src/app/demo.rs`).

## Lizenz

MIT, siehe `LICENSE`.
