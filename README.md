<div align="center">

**Deutsch** · [English](README.en.md)

<img src="docs/images/app-icon.svg" width="112" alt="Logo: Schallplatte mit korallfarbener Mitte">

# yt-dpl-suite

**Videos und Musik herunterladen, ohne Kommandozeile.**<br>
Link einfügen, Vorschau ansehen, Qualität wählen, fertig.

[![Tests](https://github.com/MESTE92/yt-dpl-suite/actions/workflows/tests.yml/badge.svg)](https://github.com/MESTE92/yt-dpl-suite/actions/workflows/tests.yml)
![Windows, macOS, Linux](https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-23262d)
![Tauri 2](https://img.shields.io/badge/Tauri-2-5ec8ff?logo=tauri&logoColor=white&labelColor=23262d)
![React 19](https://img.shields.io/badge/React-19-7fd6a0?logo=react&logoColor=white&labelColor=23262d)
![Rust](https://img.shields.io/badge/Rust-2024-ff6b5e?logo=rust&logoColor=white&labelColor=23262d)
[![Lizenz: AGPL 3.0](https://img.shields.io/badge/Lizenz-AGPL%203.0-b9a2ff?labelColor=23262d)](LICENSE)

<img src="docs/images/vorschau.png" width="820" alt="Download-Seite mit Vorschau eines Videos, Dateiname und Qualitätsauswahl">

</div>

yt-dpl-suite ist eine Desktop-App für [yt-dlp](https://github.com/yt-dlp/yt-dlp). Sie nimmt dir alles ab, was daran sonst mühsam ist: Programme installieren, aktuell halten und die richtigen Optionen kennen.

## Das kann die App

- **Vorschau vor dem Download** mit Titel, Kanal, Dauer und frei wählbarem Dateinamen
- **Video** als MP4 in bester Qualität, 1080p oder 720p
- **Nur Audio** als MP3, Opus oder M4A
- **Warteschlange** mit Pause, Fortsetzen und Wiederholen. Zwei Downloads laufen gleichzeitig, der Rest wartet.
- **Weitermachen nach dem Neustart:** Angefangene Downloads setzen dort fort, wo sie aufgehört haben.
- **Richtet sich selbst ein:** yt-dlp, ffmpeg und Deno werden geladen, geprüft und aktualisiert. Hast du sie schon installiert, benutzt die App deine Versionen und lässt sie unverändert.
- **Für alle bedienbar:** Tastatur, Screenreader, drei Schriftgrößen, hoher Kontrast und reduzierte Bewegung
- **Deutsch und Englisch**, dazu sieben Akzentfarben

## Einblicke

<table>
  <tr>
    <td width="50%"><img src="docs/images/warteschlange.png" alt="Warteschlange mit laufenden, wartenden und fehlgeschlagenen Downloads"><br><sub><b>Warteschlange</b> · Fehler werden erklärt und lassen sich wiederholen</sub></td>
    <td width="50%"><img src="docs/images/nur-audio.png" alt="Leere Download-Seite im Audio-Modus mit Schallplatte in Himmelblau"><br><sub><b>Nur Audio</b> · die Schallplatte dreht sich, beim Laden schneller</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/abgeschlossen.png" alt="Liste der fertigen Downloads mit Knöpfen zum Abspielen und Anzeigen"><br><sub><b>Abgeschlossen</b> · abspielen oder im Ordner zeigen</sub></td>
    <td><img src="docs/images/einstellungen.png" alt="Einstellungen mit Sprache, Ordner, Akzentfarbe und Standard-Preset"><br><sub><b>Einstellungen</b> · Änderungen sind sofort sichtbar</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/hoher-kontrast.png" alt="Warteschlange mit hohem Kontrast auf schwarzem Grund"><br><sub><b>Hoher Kontrast</b> · Schwarz, Weiß und eine Akzentfarbe</sub></td>
    <td><img src="docs/images/einrichtung.png" alt="Einrichtung mit Fortschritt für yt-dlp, ffmpeg und Deno"><br><sub><b>Erster Start</b> · die App holt sich, was sie braucht</sub></td>
  </tr>
</table>

## Installieren

Fertige Installer baut der Ablauf [„Installer“](https://github.com/MESTE92/yt-dpl-suite/actions/workflows/installers.yml). Öffne dort den neuesten erfolgreichen Durchlauf und lade unter „Artifacts“ die Datei für dein System. Dafür musst du bei GitHub angemeldet sein.

| System | Datei |
|---|---|
| Windows 10 und 11 (x64) | `-setup.exe` |
| macOS ab 12, Apple Silicon oder Intel | `.dmg` |
| Linux (x64) | `.AppImage` oder `.deb` |

Die Installer sind noch nicht mit einem gekauften Zertifikat signiert. Deshalb fragt dein System beim ersten Start nach:

- **macOS:** App einmal öffnen und die Meldung schließen. Danach unter *Systemeinstellungen → Datenschutz & Sicherheit* auf *Dennoch öffnen* klicken.
- **Windows:** Im blauen Fenster auf *Weitere Informationen* und dann auf *Trotzdem ausführen* klicken.

## Sicherheit

- Jedes geladene Programm wird vor dem Einsatz **per SHA-256 geprüft** und einmal probeweise gestartet. Schlägt etwas fehl, bleibt die alte Version.
- Die Oberfläche darf **keine Programme starten** und keine Dateipfade übergeben. Sie kennt nur eine kurze, feste Liste von Befehlen.
- Links und Dateinamen gelangen **nie durch eine Shell** und können keine Optionen von yt-dlp auslösen.
- Vorhandene Dateien werden **nie überschrieben**. „Entfernen“ löscht nur den Listeneintrag.
- Keine Konten, keine Statistik, keine Werbung. Verbindungen gehen nur zur Videoseite und zu den Quellen der drei Programme.

## Mitentwickeln

Du brauchst [Node.js](https://nodejs.org) ab Version 22, [Rust](https://rustup.rs) und die [Systempakete für Tauri](https://tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev      # App starten
npm run dev            # nur die Oberfläche im Browser, mit Beispieldaten
npm run tauri build    # Installer für das eigene System bauen
```

| Befehl | Prüft |
|---|---|
| `npm test` | Logik und Seiten der Oberfläche |
| `npm run test:e2e` | Abläufe und Barrierefreiheit in Chromium und WebKit |
| `npm run test:rust` | Downloads, Warteschlange, Updates mit Ersatzprogrammen |
| `npm run screenshots` | erzeugt die Bilder dieser Seite neu |

Wie die Teile zusammenspielen, steht in [docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md).

## Lizenz

Copyright © 2026 MESTE92. yt-dpl-suite steht unter der [GNU Affero General Public License 3.0](LICENSE) (nur Version 3).

Du darfst die App frei nutzen, verändern und weitergeben. Gibst du sie weiter, auch verändert, muss der vollständige Quellcode unter derselben Lizenz verfügbar sein. Das gilt auch, wenn du eine veränderte Fassung über ein Netzwerk anbietest. Es gibt keine Gewährleistung.

## Rechtliches

Lade nur Inhalte herunter, die du herunterladen darfst, zum Beispiel eigene Videos oder frei lizenzierte Werke. Beachte das Urheberrecht und die Bedingungen der jeweiligen Seite.

Die App ist kein offizielles Produkt der verwendeten Projekte. Sie lädt sie aus deren Quellen und liefert sie nicht mit: [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense), [ffmpeg](https://ffmpeg.org) (GPL 3.0) und [Deno](https://deno.com) (MIT). Die Schriften [Outfit](https://github.com/Outfitio/Outfit-Fonts) und [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) stehen unter der SIL Open Font License.

---

<div align="center"><sub>Idee und Design von <a href="https://github.com/MESTE92">MESTE92</a>, umgesetzt mit <a href="https://claude.com/claude-code">Claude Code</a>.</sub></div>
