# SolidDraw

2D-CAD für macOS auf Deutsch: Zeichnen, Bemaßen, Schraffieren, Layer, Blöcke, Symbolbibliothek,
parametrische Abhängigkeiten, Blätter mit Schriftfeld und Plotten als PDF, PNG oder SVG. Bedient
wird es über das Menüband oder die Befehlszeile (`LINIE`, `KREIS`, `STUTZEN`, auch `L`, `C`, `TR`).

SolidDraw ist die „2D-Konstruktion“ von SolidWork als eigene Anwendung. SolidWork enthält sie
weiterhin; die beiden Programme sind unabhängig und teilen keine Einstellungen. 3D-Modellierung
gibt es hier nicht: „In SolidWork öffnen“ übergibt eine Zeichnung an SolidWork.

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
./scripts/bundle.sh          # SolidDraw.app
```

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
