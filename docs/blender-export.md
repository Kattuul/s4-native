# Export eigener Renderings in Grafikpakete (2×/3×)

**Deutsch** · [English](blender-export.en.md)

**Status:** Arbeitsgrundlage ab AP 4K-04. Beschreibt, wie eigene, außerhalb des Repositorys modellierte und gerenderte Grafiken (z. B. in Blender) in die Pakete großer Grafiken (`.s3hd`) übernommen werden — in doppelter (2×) oder dreifacher (3×) Größe. Es werden keine Spieldateien, Modelle oder Renderings ins Repository gegeben; die Pakete bleiben wie die Spielegrafiken selbst lokal.

## Werkzeuge

| Werkzeug | Zweck |
|---|---|
| `tools/hd/make_packs.py <Spielordner> --factor 2\|3` | Hochgerechnete Basispakete aus der eigenen Spielkopie (KI-Upscaler). Faktor 2 schreibt `S3HD0001` wie bisher, Faktor 3 schreibt `S3HD0002` mit dem Faktor als Little-Endian-u32 im Kopf. Pakete verschiedener Faktoren brauchen getrennte `--out`-Ordner; ein vorhandenes Paket anderen Faktors wird mit Meldung abgelehnt statt übersprungen oder überschrieben. |
| `tools/hd/blender_pack.py BASIS.s3hd PLAN.json --factor 2\|3 --out ZIEL.s3hd [--keep-unplanned]` | Übernimmt eigene Renderings in ein Paket. Das Basispaket liefert nur die Eintragsschlüssel (Offset, Kleider, Art, Folge, Bild) und wird nur gelesen. |

Beide brauchen nur Python 3 mit Pillow; `make_packs.py` zusätzlich upscayl-bin mit den genannten Modellen.

## Die Export-Pipeline für eigene Renderings

Ein Motiv wird mit dem `render_scale`-fachen der Spielpixel gerendert (üblich: 6×, damit 2× und 3× aus demselben Rendering entstehen). `blender_pack.py` verkleinert es mit einem Box-Filter um `render_scale // factor` auf den Zielfaktor, schneidet es auf den Inhalt zu (Alpha über 7; die linke/obere Ecke wird auf ein Vielfaches des Faktors abgerundet, damit der Anker exakt bleibt) und rechnet die Position um: `x = crop_links // factor - anker_x`, `y = crop_oben // factor - anker_y`. Breite und Höhe sind die Crop-Größe in Ausgabepixeln. Faktor 2 schreibt `S3HD0001` (bitkompatibel zum bisherigen Format), Faktor 3 `S3HD0002` mit dem Faktor im Kopf; die 40-Byte-Einträge sind unverändert (`s3/play/src/hdpack.rs`).

Wichtig: Die Crop-Ecke muss auf ein Vielfaches **des Ausgabefaktors** gerundet werden (bei 3× also durch 3 teilbar, nicht nur gerade). Eine Rundung auf gerade Zahlen, wie sie die alten 2×-Skripte benutzten, erzeugt bei 3× Ankerfehler bis zu zwei Ausgabepixel.

## Plan-Schema

```json
{
  "render_scale": 6,
  "file": "13",
  "entries": [
    {"kind": 1, "sequence": 13, "picture": 0, "image": "h_13_0_figur.png",
     "canvas": [200, 170], "anchor": [85, 105]},
    {"kind": 0, "sequence": 16, "picture": 0, "image": "h_13_0_schatten.png",
     "canvas": [200, 170], "anchor": [85, 105]}
  ]
}
```

- `render_scale`: Vielfaches der Spielpixel, in dem gerendert wurde; muss durch den Faktor teilbar sein.
- `file` (optional): zweistellige Nummer der Grafikdatei. Heißt das Basispaket `<NN>.s3hd`, muss die Nummer dazu passen — so wird ein Plan nie versehentlich auf das Paket einer anderen Datei angewendet (das Packformat selbst enthält keine Dateinummer).
- `kind`: 1 = Bild (RGBA), 0 = Schatten (nur Deckung, der Alphakanal).
- `sequence`, `picture`: identifizieren den Eintrag im Basispaket.
- `image`: PNG mit genau `canvas × render_scale` Pixeln; relative Pfade gelten ab dem Ordner des Plans.
- `canvas`: Leinwand in Spielpixeln; `anchor`: Position des Objekts darin in Spielpixeln.
- `light`, `share` (optional): Graustufen-PNGs gleicher Größe mit Helligkeit und Anteil der Spielerfarbe. Sie sind genau dann nötig, wenn der Basiseintrag Kleider hat (spielergefärbte Grafik), und werden sonst abgelehnt.

Ohne `--keep-unplanned` enthält das Ergebnis **nur** die geplanten Einträge (ein partielles Paket). Mit `--keep-unplanned` werden die übrigen Einträge des Basispakets mitkopiert — das verlangt ein Basispaket **desselben Faktors**, sonst bricht das Werkzeug mit Meldung ab.

Fehlerfälle brechen mit klarer Meldung ab und schreiben nichts: ungültiger Faktor, `render_scale` kein Vielfaches, unbekannter oder mehrdeutiger Schlüssel, doppelte Planeinträge, falsche Bildgröße, leeres Bild, Position/Größe passt nicht ins Packformat, Kleider ohne `light`/`share`.

## Bewegte Grafiken

Eine Grafik kann sich von selbst bewegen, zum Beispiel eine Fahne. Dazu enthält das Paket neben dem gewöhnlichen Eintrag bis zu 63 weitere Bilder: gleicher Offset, als Art `0x40 + i` für ein Bild und `0x80 + i` für einen Schatten, mit i ab 1 und ohne Lücke. Der gewöhnliche Eintrag ist das erste Bild; jedes Bild steht 64 ms, danach beginnt die Folge von vorn. Ein Schatten hat auch hier 1 Byte je Punkt. Fassungen von `s3play` ohne diese Ergänzung zeigen nur das erste Bild. Alle Bilder kommen aus demselben Paket, Jahreszeitenpakete mischen sich nicht mit dem Paket ohne Jahreszeit (`s3/play/src/hdpack.rs`, Test `a_moving_graphic_has_all_its_pictures`).

`blender_pack.py` legt solche Bilder nicht neu an: `kind` im Plan benennt immer einen Eintrag des Basispakets. Mit `--keep-unplanned` kopiert es vorhandene weitere Bilder unverändert mit.

## Fallback-Semantik bei partiellen Paketen (verbindlich seit AP 4K-02, in AP 4K-04 gepinnt)

Ein Paket wird nur verwendet, wenn sein erklärter Faktor zu `--hd-factor` passt; sonst gilt es als leer (einmalige zweisprachige Meldung), und ein 2×-Paket wird niemals still als 3× gelesen. Innerhalb eines passenden Pakets gilt die Rückgriffskette **je Grafik**: Jahreszeitenpaket mit passendem Faktor → Paket ohne Jahreszeit mit passendem Faktor → eigene Grafik des Spiels, um den Faktor des Composers vergrößert (`s3/play/src/hdpack.rs`, Tests `a_partial_pack_falls_back_per_graphic`, `a_pack_of_another_factor_is_not_used`).

Daraus folgt für die Roadmap-Regel „Solange ein neues Motiv fehlt, erscheint die hochgerechnete Fassung oder das Original“ (ROADMAP Ziel 4): Ein partielles 3×-Paket zieht **keine** intakten Grafiken auf das Original zurück — jede fehlende Grafik fällt einzeln zurück. Für ein stimmiges 3×-Bild braucht der HD-Ordner deshalb zu jeder Datei ein 3×-Paket: die hochgerechnete Basis (`make_packs.py --factor 3`) plus die eigenen Motive (`blender_pack.py --factor 3`, mit `--keep-unplanned` auf gleicher Faktorbasis oder als eigenes partielles Paket danebenstehend — dann gilt je Grafik die Kette oben). Fehlt beides, erscheint das Original vergrößert; das ist der definierte Fallback, kein Fehler.

## Herkunft je Motiv ausweisen

Native gerenderte Grafik, KI-hochgerechnete Grafik und bloße Neuskalierung (Resampling) sind **nicht** gleichzusetzen. Wer Pakete weitergibt oder vermisst, weist je Motiv die Herkunft aus (im lokalen Manifest, nicht im Repository): „nativ gerendert aus eigenem Modell“, „KI-hochgerechnet aus der Spielkopie“ oder „resampled/Original“. Eine mit Filtern hochskalierte 2×-Grafik darf nicht als native 3×-Detailgrafik bezeichnet werden. Die Messgrundlage (`docs/messgrundlage-4k.md`) und das Evidenzregister verlangen dieselbe Trennung.

## Speicher abschätzen

Vor großen Exporten: freie Platz prüfen und Reserve halten. Die Pixeldaten skalieren mit dem Quadrat des Faktors — ein 3×-Paket ist je Grafik etwa (3/2)² = 2,25× so groß wie die 2×-Fassung; Schatten kosten 1 Byte/Pixel, Bilder 4, spielergefärbte 6. Faustformel je Motiv: `Leinwand × factor × factor × Bytes-pro-Pixel`, abzüglich des Zuschnitts. Die Pakete liegen lokal und werden nicht committet.

## Grenzen

- Die Renderings und Modelle bleiben lokal; ins Repository gehören nur die Werkzeuge, das Schema, synthetische Tests und diese Doku.
- Spielergefärbte Grafiken (Kleider) brauchen die Helligkeits-/Anteilskanäle; aufwendige Figuren-Pipelines (z. B. mit separat gerenderten Masken) werden lokal angepasst, das Muster steht hier und in `s3/play/src/hdpack.rs`.
- Eine physische 4K-Ausgabe beweist dieser Export nicht; dafür gilt `docs/messgrundlage-4k.md`.
