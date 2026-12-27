# Designrichtlinie für die Grafik

**Deutsch** · [English](designrichtlinie-grafik.en.md)

**Status:** Fassung vom 26.12.2026, verbindlich ab Aufnahme in den Hauptzweig (`main`).

Diese Richtlinie gilt für alle neu gestalteten Grafiken im Spiel: Landschaft, Boden, Gebäude, Figuren, Tiere, Waren und Effekte. Bereits angenommene Grafiken bleiben gültig und werden nur auf ausdrücklichen Wunsch überarbeitet. Launcher, Menüs und Schrift sind nicht Teil dieser Fassung.

**Muss** heißt: Eine Abweichung braucht die Zustimmung des Maintainers. **Soll** heißt: Eine Abweichung ist möglich, wird aber beim Vorlegen begründet.

Bei Widersprüchen gilt diese Reihenfolge:

1. ausdrückliche Entscheidung des Maintainers zum einzelnen Motiv
2. diese Richtlinie
3. das Original im Spiel
4. die Aussagen des Originalteams (Abschnitt 9)

## Historische Grundlage

Diese Richtlinie orientiert sich am Entwicklungsprozess des Originals. 1998 berichtete das Team von Blue Byte in der dreiteiligen Serie „Das Tagebuch der Siedler 3-Macher“ in der Zeitschrift PC Games, wie Grafik, Animationen und Engine im Jahr 1997 entstanden. Regeln, die darauf zurückgehen, tragen einen Verweis:

- **[Q1]** PC Games 8/98: Stilziele, Texturen, Landschaft
- **[Q2]** PC Games 9/98: Figuren, Skelett, Animationen, Baustellen
- **[Q3]** PC Games 10/98: Gebäude, Dächer, Licht

Regeln ohne Verweis stammen aus Entscheidungen des Maintainers, aus Messungen am Original oder aus den Anforderungen dieses Projekts. Abschnitt 9 zeigt, was übernommen, angepasst oder ersetzt wurde, und nennt die vollständigen Quellen.

## 1. Leitbild

Die Welt wirkt **freundlich, knuddelig und handgemacht, nie steril** [[Q1]](#quellen). Wer das Original kennt, erkennt jedes Motiv sofort wieder und sieht mehr Einzelheiten als früher. Vorbild für den Umgang mit dem Original ist *Age of Empires II: Definitive Edition*. Stilvorlage im Projekt ist die vom Maintainer angenommene Musterszene.

- Neue Grafiken **müssen** das Original nachbilden: nichts weglassen, nichts hinzufügen.
- Fotorealismus und glatter Render-Look sind zu vermeiden [[Q1]](#quellen) [[Q2]](#quellen) [[Q3]](#quellen).
- Lesbarkeit in Spielgröße geht vor Detailreichtum in der Vergrößerung.

## 2. Formen und Proportionen

**Grundsatz: lebendige Umrisse, saubere Anschlüsse.** Das Originalteam vermied gerade, starre Kanten bewusst [[Q1]](#quellen) [[Q3]](#quellen). Die bündigen Anschlüsse sind eine Vorgabe des Maintainers.

| Leicht unregelmäßig | Bündig und lückenlos |
|---|---|
| Umrisse von Mauern und Dächern | Balken auf Pfosten und Bodenbalken |
| Kanten von Steinen, Ziegeln und Brettern | Schrägbalken in der Ebene des Fachwerks |
| Oberflächen von Holz, Putz und Stroh | Fenstersimse, genau so breit wie die Öffnung |
| Größe und Lage einzelner Steine | Türschwellen, Trittsteine, Anbauten |

- Unregelmäßigkeit **muss** wie Handarbeit aussehen, nicht wie ein Baufehler. Tragende Teile stehen nicht schief, und nichts schwebt.
- Die Unregelmäßigkeit bleibt so klein, dass Umriss und Lage des Originals erhalten sind.
- Gegenstände dürfen einander nicht durchdringen.
- Kleine, wichtige Teile wie Werkzeuge und Waffen **sollen** etwas übergroß sein, soweit das Original das zeigt [[Q2]](#quellen).

## 3. Farbe, Material und Licht

- **Farben:** Ausgangspunkt ist der gemessene Farbton des Originals, etwas ruhiger und dunkler. Bei Dächern gilt der ruhige, dunklere Rotton des Sägewerks. Motive bleiben trotzdem deutlich vom Boden unterscheidbar.
- **Material:** matt, mit sichtbarer Struktur, kleinen Unebenheiten [[Q1]](#quellen) und zurückhaltenden Gebrauchsspuren.
- **Texturen:** prozedural in Blender erzeugt, mit handgemachter Wirkung nach dem Vorbild der handgemalten Originaltexturen [[Q3]](#quellen). Fremde Texturen und Bilder aus dem Original dürfen nicht in die Modelle gelangen.
- **Licht:** Die Sonne steht 56° hoch und kommt von links vorn. Alle Motive nutzen dieselbe Beleuchtung. Die Lichtwirkung wird sorgfältig geprüft, denn schon das Originalteam trieb dafür viel Aufwand [[Q3]](#quellen).
- **Schatten:** Sie werden als eigenes Bild ausgegeben. Ihre Richtung wird am Originalschatten eingepasst.

## 4. Gebäude

- Fertiges Gebäude und Baustufe **müssen** beide geprüft und vorgelegt werden. Gerenderte Baustellen mit Gerüst gehören zum Original [[Q2]](#quellen).
- **Dächer** haben Vorrang, weil der Blickwinkel sie stark betont [[Q3]](#quellen). Die Dachform wird am Umriss des Originals geprüft.
- Strohdächer laufen ohne Naht oder Wulst über den First. Schieferdächer sind geschlossen und haben etwas Patina. Ziegel stehen nur über, wenn das Original es zeigt.
- An der Dachspitze sitzt genau ein Firstbalken in der Mitte. Balkenköpfe am Giebel sind auf beiden Dachseiten gleich gesetzt.
- Türöffnungen reichen bis zum Boden. Trittsteine liegen davor und verstellen den Eingang nicht.
- Im Rohbau sind alle Teile verbunden, auch Anbauten. Streben werden am Original einzeln gezählt.
- Durch Fugen darf kein Gelände scheinen. Zur Kontrolle wird das Bild auf Magenta gelegt.
- Unklare Gegenstände werden vergrößert neben dem Original bestimmt. Bleibt Zweifel, wird der Maintainer gefragt.
- Jedes Volk erhält eine eigene, wiedererkennbare Bauweise. Für neue Völker wird sie vor dem ersten Gebäude anhand des Originals und von Fachquellen zur Baukunst festgehalten, wie es das Originalteam bei den asiatischen Gebäuden tat [[Q3]](#quellen).

## 5. Figuren, Tiere und Animationen

- Köpfe, Hände, Werkzeuge und Waffen **dürfen** übertrieben sein, damit der Beruf in Spielgröße erkennbar bleibt. Im Original sind Siedler im Schnitt nur 32 Pixel hoch [[Q2]](#quellen).
- Jedes Volk hat **eine Grundfigur**. Berufe und Ränge entstehen durch austauschbare Kleidung, Werkzeuge und Ausrüstung [[Q2]](#quellen).
- Alle Figuren eines Körperbaus nutzen **ein gemeinsames Skelett**, damit Bewegungen wie Gehen oder Bücken wiederverwendbar sind [[Q2]](#quellen).
- Die Grundfigur **muss** vom Maintainer angenommen sein, bevor Berufe daraus entstehen. Auch im Original wurde sie vor der Serienarbeit gemeinsam abgestimmt [[Q2]](#quellen).
- Bildzahl, Reihenfolge und Blickrichtungen entsprechen dem Original. Richtungen werden einzeln gerendert, nicht gespiegelt. Das Original nutzt sechs Richtungen [[Q2]](#quellen).
- Figur, Spielerfarbe und Schatten werden getrennt ausgegeben. Schon das Originalteam renderte für die Spielerfarben mehrere Ebenen [[Q2]](#quellen).
- Bewegungen werden als Ablauf in Spielgeschwindigkeit geprüft, nicht nur als Einzelbilder.

## 6. Boden, Wasser und Übergänge

- Der Boden ist flach und feinkörnig. Seine Zeichnung entsteht aus Farbe, nicht aus starkem Relief.
- Er bleibt ruhig genug, dass Gebäude und Figuren sich abheben. Große Halme und harte Kontraste sind zu vermeiden.
- Übergänge verdienen besondere Sorgfalt; das Originalteam entwickelte dafür Hunderte kleiner Muster [[Q1]](#quellen). Sie sind gezackt und ausgefranst. Wüste, Sumpf und Lava haben einen erdigen, ungleich breiten Saum.
- Ufer haben keinen dunklen Schein und keinen Schaumstreifen.
- Wasser bewegt sich ruhig: Teiche mit leichten Wellen, Bäche fließen zur Mündung.
- Kacheln dürfen in der Fläche keine sichtbare Wiederholung zeigen. Im Original sind sie 128×128 Pixel groß und aneinandersetzbar [[Q1]](#quellen).

## 7. Werkzeuge und technische Vorgaben

**Blender ist das bevorzugte Werkzeug** für Modelle, Materialien, Animationen und das Rendern. Es übernimmt die Rolle, die 3D Studio Max und Photoshop im Original hatten [[Q1]](#quellen) [[Q2]](#quellen).

- Modelle **sollen** über eigene Python-Skripte entstehen, damit jedes Bild wiederholbar ist.
- Dateien **müssen** einheitlich nach Motiv, Bewegung, Richtung und Bildnummer benannt sein. Das Originalteam brauchte wegen der Bildmenge ebenfalls ein festes Schema [[Q2]](#quellen).
- Andere Werkzeuge sind erlaubt, wenn Blender eine Aufgabe nicht sinnvoll löst, etwa beim Vergleichen, Farbangleich oder Verpacken. Ein Ersatz für Blender beim Gestalten braucht die Zustimmung des Maintainers.
- Originalgrafiken und daraus abgeleitete Bilder werden nicht zu Onlinediensten hochgeladen.
- KI-Hochrechnung füllt Lücken, bis ein Motiv neu gestaltet ist. Sie ersetzt kein Modell.

| Vorgabe | Wert |
|---|---|
| Projektion | Parallelprojektion, Kamera 45° hoch, Gebäude um 45° gedreht |
| Maßstab | 1 Blender-Einheit = 1 Originalpixel |
| Ursprung | Ankerpunkt des Originals |
| Rendern | 6-fach, verkleinert auf 2-fach (WQHD) oder 3-fach (4K) |
| Sonne | 56° hoch, 27,5° vom Betrachter weg, Stärke 4,7, Farbe (1; 0,95; 0,86) |
| Himmelslicht | 0,2 |
| Bildzeit im Spiel | Ziel unter 13 ms |

Blickwinkel und Sonne sind für die römischen Gebäude geprüft. Vor dem ersten Gebäude eines weiteren Volkes sind sie am Original nachzumessen.

## 8. Arbeitsablauf und Abnahme

Der Ablauf folgt dem des Originalteams: von der Skizze über das Modell und die Probelandschaft [[Q1]](#quellen) zur gemeinsam abgestimmten Grundfigur und erst dann zur Serie [[Q2]](#quellen).

1. **Original ansehen:** Motiv, Baustufen und Bewegungen vergrößert betrachten, Umriss, Schatten und Farben messen.
2. **Entwurf klären:** Gegenstände bestimmen und offene Fragen stellen. Bei Völkern und Grundfiguren zuerst eine Skizze oder ein einfaches Formmodell zeigen.
3. **Modellieren:** erst Form und Proportionen, dann Material und Einzelheiten.
4. **Probe rendern** und stark vergrößert neben das Original legen.
5. **Prüfen:** Umriss, Schatten, Farbmittel, Lücken und Durchdringungen.
6. **In der Szene ansehen:** im Spiel neben bereits angenommenen Motiven, nicht nur freigestellt. Dabei die Bildzeit messen.
7. **Vorlegen:** Original und neue Fassung nebeneinander. Offen nennen, was nicht im echten Spielablauf gesehen wurde.
8. **Urteil des Maintainers:** annehmen oder nachbessern. Neue allgemeine Hinweise werden in diese Richtlinie übernommen.

Gearbeitet wird in kleinen, zusammengehörigen Gruppen. Die nächste Gruppe beginnt nach dem Urteil zur vorherigen.

**Prüfliste vor dem Vorlegen**

- [ ] Nichts fehlt, nichts ist hinzugekommen.
- [ ] Umrisse sind lebendig, alle Anschlüsse bündig.
- [ ] Nichts schwebt, durchdringt sich oder lässt Gelände durchscheinen.
- [ ] Farben sind ruhig und nah am Original, Oberflächen matt und nicht steril.
- [ ] Das Motiv ist in normaler Spielgröße sofort erkennbar.
- [ ] Baustufen, Schatten, Spielerfarben und Animationen sind geprüft.
- [ ] Das Motiv passt im Spiel zu seinen Nachbarn, die Bildzeit ist gemessen.

**Rechtliches:** Modelle und gerenderte Bilder bleiben lokal, solange ihre Weitergabe nicht geklärt ist. Originalgrafiken, Spielaufnahmen und Zeitschriftenscans gehören nicht ins Repository.

## 9. Herkunft der Regeln

### Vom Original zur Richtlinie

| Vorgehen des Originalteams | Beleg | Umsetzung hier | Abschnitt |
|---|---|---|---|
| Knuddeliger, freundlicher Grundton | Q1, S. 238 | übernommen | 1 |
| Keine sterilen Bilder | Q1, S. 238 | übernommen | 1, 3 |
| Keine geraden Gebäudekanten | Q1, S. 238; Q3, ab S. 20 | übernommen für Umrisse und Oberflächen; Anschlüsse bleiben bündig | 2 |
| Zu realistische Figurenstudien verworfen, Proportionen übertrieben | Q2, ab S. 26 | übernommen | 1, 2, 5 |
| Kräftige, kontrastreiche Farben | Q1, S. 238 | **angepasst:** ruhiger und dunkler, nach Entscheidung des Maintainers | 3 |
| Handgemalte Texturen | Q3, ab S. 20 | **angepasst:** prozedural in Blender, mit handgemachter Wirkung | 3 |
| Aufwendig gesetztes Licht | Q3, ab S. 20 | übernommen | 3 |
| Besonderer Wert auf Dächern | Q3, ab S. 20 | übernommen | 4 |
| Fachliteratur zur asiatischen Baukunst | Q3, ab S. 20 | übernommen für alle weiteren Völker | 4 |
| Gerenderte Baustellen mit Gerüst | Q2, ab S. 26 | übernommen | 4 |
| Grundfigur je Volk, gemeinsames Skelett | Q2, ab S. 26 | übernommen | 5 |
| Sechs Richtungen, mehrere Ebenen für Spielerfarben | Q2, ab S. 26 | übernommen | 5 |
| Viele Muster für Bodenübergänge | Q1, S. 238 | übernommen | 6 |
| Festes Benennungssystem für Dateien | Q2, ab S. 26 | übernommen | 7 |
| 3D Studio Max und Photoshop | Q1, S. 238; Q2, ab S. 26 | **ersetzt** durch Blender | 7 |
| Erst Skizze, dann 3D-Modell | Q1, S. 236 und 238 | übernommen | 8 |
| Prüfung in einer nachgebauten 3D-Landschaft | Q1, S. 238 | übernommen als Prüfung im Spiel | 8 |

### Quellen

- **Q1:** „Das Tagebuch der Siedler 3-Macher (Teil 1): Schöpfungsgeschichte“, mit Berichten von Volker Wertich und Torsten Hess. In: PC Games 8/98, S. 236–238. [Scan bei archive.org](https://archive.org/details/PC.Games.N071.1998.08-fl0n/page/n236/mode/1up)
- **Q2:** „Das Tagebuch der Siedler 3-Macher (Teil 2)“, protokolliert von Petra Maueröder. In: PC Games 9/98, ab S. 26. [Scan bei archive.org](https://archive.org/details/PC.Games.N072.1998.09-fl0n/page/26/mode/1up)
- **Q3:** „Das Tagebuch der Siedler 3-Macher (Teil 3)“, protokolliert von Petra Maueröder. In: PC Games 10/98, ab S. 20. [Scan bei archive.org](https://archive.org/details/PC.Games.N073.1998.10-fl0n/page/n19/mode/1up)

Abgerufen am 26.12.2026. Alle Inhalte sind in eigenen Worten zusammengefasst.

**Grenze der Auswertung:** Q1 wurde an den Seitenbildern gelesen, Q2 und Q3 nur über die automatische Texterkennung. Seitenangaben innerhalb von Q2 und Q3 sind deshalb nicht genauer genannt.
