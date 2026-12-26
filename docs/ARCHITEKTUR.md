# Architektur

Die App besteht aus zwei Teilen. Die **Oberfläche** (React, TypeScript) zeigt an und nimmt Eingaben entgegen. Der **Rust-Teil** lädt, prüft, speichert und startet Programme.

```mermaid
flowchart LR
  UI["Oberfläche<br>src/"] -- "16 feste Befehle" --> CMD["commands/"]
  CMD --> QUEUE["queue/<br>Warteschlange"]
  CMD --> TOOLS["tools/<br>Hilfsprogramme"]
  CMD --> SET["settings.rs"]
  QUEUE --> DL["downloader/<br>ein Download"]
  DL --> PROC["process.rs<br>startet und beendet Programme"]
  TOOLS --> PROC
  QUEUE -- "Ereignisse" --> UI
  TOOLS -- "Ereignisse" --> UI
```

## Oberfläche (`src/`)

| Ordner | Aufgabe |
|---|---|
| `app/` | Zustand der App: Einstellungen, Vorschau, Hinweise, Verbindung zum Rust-Teil |
| `backend/` | Schnittstelle zum Rust-Teil und ein Ersatz mit Beispieldaten für Browser und Tests |
| `components/` | wiederverwendbare Bausteine wie Knopf, Umschalter und Fortschrittsbalken |
| `layout/`, `pages/` | Titelleiste, Seitenleiste und die fünf Seiten |
| `i18n/` | alle Texte auf Deutsch und Englisch |
| `styles/` | Farben, Maße und Bewegungen |

Fehlt ein Text in einer Sprache, meldet das schon TypeScript.

## Rust-Teil (`src-tauri/src/`)

| Modul | Aufgabe |
|---|---|
| `commands/` | dünne Schicht zwischen Oberfläche und Logik |
| `downloader/` | Optionen für yt-dlp, Fortschritt, Dateinamen, Fehlertexte einordnen |
| `queue/` | Reihenfolge, Pause, Neustart und die gespeicherten Listen |
| `tools/` | yt-dlp, ffmpeg und Deno finden, laden, prüfen und austauschen |
| `process.rs` | startet Programme als Gruppe, damit beim Beenden nichts übrig bleibt |
| `settings.rs`, `storage.rs` | Einstellungen und sicheres Schreiben von Dateien |

## Ablauf eines Downloads

1. Der Link wird geprüft: nur `http` und `https`, keine Leerzeichen, höchstens 4096 Zeichen.
2. yt-dlp arbeitet in einem eigenen Unterordner `.yt-dpl-suite/<Kennung>` im Download-Ordner. Dort liegt auch das Teilstück für „Fortsetzen“.
3. Der Fortschritt kommt über feste Markierungen in der Ausgabe und läuft nie rückwärts.
4. Erst die fertige Datei wird verschoben. Ist der Name vergeben, bekommt sie eine Nummer.

## Ablauf bei jedem Start

1. Liegt eine eigene Kopie im App-Ordner, wird sie benutzt und im Hintergrund nach einer neuen Ausgabe gesucht.
2. Sonst wird ein installiertes Programm benutzt und nie verändert. Nur ein veraltetes yt-dlp ersetzt die App durch eine eigene Kopie, denn alte Versionen scheitern oft an YouTube.
3. Fehlt ein Programm, erscheint die Einrichtung.

Eine neue Fassung wird erst geladen, dann mit der Prüfsumme verglichen, dann testweise gestartet und zuletzt eingesetzt. Das passiert nur, wenn gerade nichts herunterlädt. ffmpeg erscheint fast täglich neu und ist groß, deshalb wird die eigene Kopie höchstens alle 30 Tage ersetzt.

| Programm | Quelle |
|---|---|
| yt-dlp | GitHub-Releases von `yt-dlp/yt-dlp`, auf dem Mac die schnellere Ordner-Fassung |
| ffmpeg für Windows und Linux | GitHub-Releases von `yt-dlp/FFmpeg-Builds` |
| ffmpeg für macOS | `ffmpeg.martin-riedl.de` |
| Deno | GitHub-Releases von `denoland/deno` |

## Tests

Die Rust-Tests nutzen `examples/fake_tool.rs` als Ersatz für alle vier Programme und einen kleinen Webserver auf dem eigenen Rechner. So lassen sich auch Abbrüche, falsche Prüfsummen und Neustarts ohne Internet prüfen.

Die Probe mit echten Programmen startet nur auf Wunsch:

```bash
cd src-tauri
cargo test real_world -- --ignored --nocapture
```
