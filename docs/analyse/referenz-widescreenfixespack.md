# Referenzanalyse WidescreenFixesPack (Ziel 1, WP0)

**Deutsch** · [English](referenz-widescreenfixespack.en.md)

**Evidence-ID:** ZIEL1-WP0-REF-001

**Aussagegrenze:** Ausschließlich statische Referenzanalyse. Diese Notiz ist keine Evidence für das Verhalten der S3.EXE und kein Laufzeitnachweis.

## 1. Untersuchungsstand und Methode

| Merkmal | Feststellung | Quelle / Beobachtung | Grenze |
|---|---|---|---|
| Repository | ThirteenAG/WidescreenFixesPack | https://github.com/ThirteenAG/WidescreenFixesPack | Momentaufnahme; kein Klon |
| Branch | master | Lesender Aufruf `list_commits` mit `sha=master` am 2026-12-22 (UTC) | Spätere HEAD-Änderungen sind nicht ausgeschlossen |
| Commit | 817068c30401ef1337c060077466e3f3b01c4e3a | https://github.com/ThirteenAG/WidescreenFixesPack/commit/817068c30401ef1337c060077466e3f3b01c4e3a | Alle Datei-/Zeilenbezüge gelten nur für diesen SHA |
| Abruf | 2026-12-22 UTC; Subagenten-Abfragen 10:33:20–10:35:46 UTC, Hauptagenten-Gegenprobe am selben Tag | Protokollierte lesende Connector-Aufrufe | Kein kontinuierliches Monitoring des Repositories |
| Methode | Ausschließlich lesende GitHub-Funktionen, insbesondere `list_commits`, `get_file_contents` und `search_code`; Hauptagenten-Stichprobe mit `list_commits` und `get_file_contents` | Eigene Beobachtung der WP0-Durchführung | Keine Builds, Tests, Skripte zur Codeausführung, Klone, Installationen oder Laufzeitinstrumentierung |

## 2. Beobachtet am gepinnten Commit

| Bereich | Beobachtung | Quelle | Abdeckungsgrenze |
|---|---|---|---|
| Zweck und Struktur | Das Repository bündelt spielspezifische Plugins zur Verbesserung von Widescreen-Unterstützung und weiteren Fixes. Gemeinsame Includes-/Shared-Bestandteile, spielspezifische `source/`-Verzeichnisse, `data/` und externe Submodule sind getrennt sichtbar. | [readme.md, Z. 42–67](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/readme.md#L42-L67), [.gitmodules, Z. 1–27](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/.gitmodules#L1-L27), [source/](https://github.com/ThirteenAG/WidescreenFixesPack/tree/817068c30401ef1337c060077466e3f3b01c4e3a/source), [includes/](https://github.com/ThirteenAG/WidescreenFixesPack/tree/817068c30401ef1337c060077466e3f3b01c4e3a/includes) | Top-Level-Struktur und ausgewählte Dateien; keine vollständige Detailanalyse aller Spiel-Plugins |
| Auflösungserkennung und Enumeration | `GetDesktopRes` berücksichtigt DPI-bewusste physische Pixel und besitzt einen 640×480-Fallback. `GetDesktopDisplayMode` und `GetResolutionsList` verwenden `EnumDisplaySettingsW`; die Liste filtert unter 640×480 oder unter 16 bpp und ergänzt bei leerer Liste einen Desktopmodus. | [includes/stdafx.cpp, Z. 182–230](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/stdafx.cpp#L182-L230) | Statischer Windows-spezifischer Quelltext, primär auf den primären Monitor bezogen; kein Nachweis für S3 oder für Laufzeitverhalten |
| Aspect Ratio, FOV und HUD | Gemeinsame Hilfsfunktionen berechnen FOV-Anpassungen, Widescreen-Offsets und HUD-Aspect-Clamping. Das GTA3-Beispiel unterscheidet Menü- und 3D-Aspect sowie ratio- und pixelbasierte HUD-Vorgaben. | [includes/stdafx.cpp, Z. 64–154](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/stdafx.cpp#L64-L154), [Draw.ixx, Z. 160–179](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/Draw.ixx#L160-L179) | Beispiel und Mathematik sind spielspezifisch; keine Übertragbarkeit auf S3-HUD oder S3-Kamera bewiesen |
| Auflösungserzwingung | Das GTA3-Beispiel schreibt Breite in eine spielspezifische Spielstruktur, aktualisiert den Menü-Aspect und löst bei Layoutänderungen ein Event aus. | [Draw.ixx, Z. 202–204](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/Draw.ixx#L202-L204) und [Z. 221–223](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/Draw.ixx#L221-L223) | GTA3-spezifische Struktur und Adressen; keine S3-Adress- oder Strukturaussage |
| Konfiguration | `settings.json` beschreibt Plugin-Metadaten, Einstellseiten und Vorschläge; `FixSettings.hpp` liest Werte mit Fallback. | [settings.json, Z. 1–21](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/settings.json#L1-L21) und [Z. 53–70](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/settings.json#L53-L70), [FixSettings.hpp, Z. 6–23](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/FixSettings.hpp#L6-L23) | Nur das GTA3-Beispiel und ausgewählte Shared-Stellen; Details aller `.cfg`- und INI-Varianten offen |
| Pattern und Speicherzugriffe | Das Beispiel verwendet alternative Pattern für verschiedene Exe-Stände. Gemeinsame Header kapseln Adressauflösung, Speicherzugriffe und IAT-Hooks. | [dllmain.cpp, Z. 51–68](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/GTA3.FusionFix/dllmain.cpp#L51-L68), [gameref.hpp, Z. 12–70](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/gameref.hpp#L12-L70), [raw_mem.hpp, Z. 8–38](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/raw_mem.hpp#L8-L38), [iathook.hpp, Z. 11–45](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/iathook.hpp#L11-L45) | Keine Pattern-Bytes übernommen; Submodul-Implementierungen nicht untersucht; kein Laufzeit-Match nachgewiesen |
| Events und Mod-Konflikte | Gemeinsame Event-Hilfen und eine Konfliktprüfung für ältere WidescreenFixes sind vorhanden. | [includes/stdafx.cpp, Z. 3–62](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/includes/stdafx.cpp#L3-L62), [WidescreenFixConflict.hpp, Z. 8–63](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/source/Shared/WidescreenFixConflict.hpp#L8-L63) | Ausgewählte Implementierungsstellen; keine vollständige Event- oder Kompatibilitätsmatrix |

## 3. Lizenz und Übernahmegrenzen

- **Beobachtet:** Die Datei `license` enthält den GPL-3.0-Text; `contributing.md` enthält das Fusion Fix Contributor License Agreement für Contributions. Quellen: [license, Z. 1–4](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/license#L1-L4), [contributing.md, Z. 5–19](https://github.com/ThirteenAG/WidescreenFixesPack/blob/817068c30401ef1337c060077466e3f3b01c4e3a/contributing.md#L5-L19).
- **Abgeleitet:** Eine spätere Codeübernahme erfordert eine gesonderte Lizenzprüfung; bei GPL-Code können Copyleft-Pflichten entstehen. WP0 übernimmt weder Code noch Pattern-Bytes.
- **Einordnung:** Die CLA regelt Rechte an Contributions gegenüber dem Upstream. Aus ihr wird hier keine zusätzliche Downstream-Übernahmebeschränkung abgeleitet; ihre konkrete rechtliche Reichweite bleibt offen.
- **Offen:** Lizenzen und Implementierungen der in `.gitmodules` verwiesenen Submodule wurden nicht geprüft. Diese Notiz ist keine Rechtsberatung.

## 4. Abgeleitete Hypothesen für S3 – keine S3-Feststellungen

| Referenzkonzept | Mögliche spätere Prüffrage | Risiko / Grenze |
|---|---|---|
| Modusenumeration, Filter und Fallback | Wie werden Modi in S3 tatsächlich enumeriert, ausgewählt, gespeichert und bei Fehlern ersetzt? | WP1 muss dies unabhängig an S3.EXE belegen; Windows-/DirectDraw-Unterschiede |
| Aspect-/HUD-Hilfsfunktionen | Welche S3-Größen, HUD-Verankerungen und sichtbaren Kartenausschnitte sind später zu prüfen? | Keine FOV- oder Offset-Formel ohne eigene S3-Geometrie übernehmen; WP4 bleibt erforderlich |
| Deklarative Konfiguration mit Fallback | Welche S3-Konfigurations- und Default-Semantik ist tatsächlich vorhanden? | Keine Registry- oder Dateiannahmen aus der Referenz ableiten |
| Alternative Pattern je Exe-Stand | Wäre eine künftige S3-Änderung versionsabhängig abzusichern? | Es existiert noch kein S3-Pattern; keine Adressen oder Bytes übertragen |

## 5. Offene Punkte und Suchgrenzen

- S3.EXE wurde in WP0 nicht untersucht; jede S3-Übertragbarkeit ist offen.
- `external/*` und die Submodul-Repositories wurden inhaltlich und lizenzrechtlich nicht analysiert.
- Die Detailauswahl konzentrierte sich auf gemeinsame Dateien und `source/GTA3.FusionFix`; andere Spiel-Plugins wurden nicht vollständig gelesen.
- Die GitHub-Codesuche durchsuchte nur den indizierten Default Branch; dateibezogene Lektüre umfasste nur explizit abgerufene Pfade.
- Statische Pattern- oder Hook-Lektüre belegt weder Laufzeit-Matches noch Wirksamkeit.
- Der aktive Upstream-HEAD kann sich ändern; maßgeblich bleibt der oben gepinnte SHA.

## 6. Auswirkung auf WP1

WP1 erhält ausschließlich einen Fragenkatalog und Vergleichskonzepte: Modusenumeration, Standard-/Fallbackverhalten, Konfigurationspersistenz und Versionsbehandlung. Registry-Pfad, Werttyp, Calling Conventions, Moduswerte und die weitere Verwendung der Auflösung müssen aus eigener S3-Evidence geklärt werden. Aus WP0 folgt keine S3-Registry- oder Modusaussage.

## 7. Hauptagenten-Gegenprobe

Am 2026-12-22 (UTC) bestätigten lesende Aufrufe `list_commits` für `master` und `get_file_contents` am gepinnten SHA den HEAD, die Lizenz-/CLA-Dateien, die README sowie Stichproben der oben genannten Zeilen in `stdafx.cpp`, `Draw.ixx`, `dllmain.cpp` und `FixSettings.hpp`. Die CLA-Einordnung wurde gegenüber dem Subagentenbericht präzisiert. Der Git-Status des Projekts war nach der Subagentenarbeit weiterhin sauber.
