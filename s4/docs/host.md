# Der native Host (`s4-host`)

**Deutsch** · [English](host.en.md)

`s4-host` führt die gelifteten Module (`s4/docs/lift.md`) nativ aus, auf einem unixartigen Host, ohne Wine
und ohne Originalcode: ein Gast-Adressraum von 4 GiB (verzögertes `mmap`), die PE-Abbilder an ihren
bevorzugten Basisadressen, Importe gebunden an die Exporte der gelifteten Module oder an Implementierungen in Rust
(„Shims“), Gast-Threads als Host-Threads (eigene `Cpu`, gemeinsamer Speicher).

Der Host wurde vom ursprünglichen Projekt für Die Siedler IV geschrieben. Das Programm für jenes Spiel (`s4play`) liegt nicht mehr in
diesem Repository; `s3play` läuft auf demselben Host. Bauen und Starten beschreibt [s3/README.md](../../s3/README.md), die Schalter zur
Fehlersuche [docs/RUNNING.md](../../docs/RUNNING.md). Wo diese Seite Module wie GfxEngine, RTComp oder Bink nennt, hält sie
fest, was mit Die Siedler IV gelernt wurde.

## Was implementiert ist (`s4/host/src`)
| Modul | |
|---|---|
| `lib.rs` | Lader, Verknüpfen der Importe (`World::load_game`), Shim-Verzeichnis, Tabellen für `GetProcAddress`/`LoadLibrary` |
| `kernel32.rs`, `fs.rs` | Dateien (ohne Beachtung der Groß-/Kleinschreibung; der Gast sieht den Spielordner als `C:\S3`, standardmäßig als `C:\S4`), Heap, Threads, Events, Critical Sections, TLS, Zeit, Gebietsschemas, Konsolen-Attrappen |
| `user32.rs` | Fenster, Nachrichtenwarteschlange, Eingabezustand, `wsprintf`; das Frontend stellt Nachrichten mit `post_message` ein |
| `cursor.rs` | die Mauszeiger des Spiels, aus seinen Ressourcen dekodiert und vom Frontend angezeigt |
| `gdi.rs`, `text.rs`, `sharptext.rs` | Bitmaps/DCs, `GetPixel`/`BitBlt`, Text mit einer Systemschrift (nicht den GDI-Glyphen des Originals), eine größere Fassung der Texte für `--hd` |
| `ddraw.rs`, `ddraw/d3d.rs` | DirectDraw 7 (und `DirectDrawCreate` aus v1): Surfaces im Systemspeicher innerhalb des Gastspeichers, Lock/Blt/Flip; Direct3D 7 über `s4-gpu`, geschrieben für Die Siedler IV (`S4_D3D=0` schaltet es ab) |
| `dinput.rs` | Maus und Tastatur über DirectInput |
| `dsound.rs`, `miles.rs`, `cdaudio.rs` | DirectSound und Miles (`mss32`) mit einem eigenen Mixer; die CD-Musik aus den GOG-Dateien `Music/TrackNN.ogg` |
| `avi.rs` | Filme und Sprachausgabe der Briefings über MCI; das Video dekodiert die geliftete `ir50_32.dll` des Spiels |
| `winsock.rs` | Winsock auf BSD-Sockets (LAN) |
| `dplay.rs` | DirectPlay 4 über das lokale Netz |
| `seh.rs` | `RaiseException`/`RtlUnwind`; C++-Ausnahmen laufen über den gelifteten `__CxxFrameHandler` der MSVCRT, Fortsetzungen nach `catch` sind `GuestJump`-Panics, die die zuständige geliftete Funktion abfängt |
| `registry.rs` | eine kleine Registry in `registry.txt`, für Die Siedler III verwendet |
| `system.rs`, `compat.rs`, `handles.rs`, `audio.rs` | winmm-Timer, version, oleaut32, shell32 und weitere Aufrufe, die die Spiele brauchen |
| `present.rs` | das letzte Bild der primären Surface für das Fenster-Frontend |

## Bekannte Abweichungen / offen
* GDI-Text verwendet eine Schrift des Hosts; Text ist deshalb die Stelle, an der die Pixel absichtlich vom Original abweichen. Welche
  Schriften verwendet werden, steht in [docs/LEGAL.md](../../docs/LEGAL.md#material-dritter).
* Ergebnisse transzendenter x87-Befehle sind korrekt gerundet; die Hardware der CPU-Hersteller weicht davon hin und wieder im letzten Bit ab.
* Die beschreibbaren Dateien des Spiels liegen im Spielordner (wie beim Original).
* Codeadressen, die der Lifter nicht sehen kann (Funktionszeiger in Daten, Fortsetzungen nach `catch`), behandelt er heuristisch;
  eine übersehene zeigt sich als „nothing lifted at <address>“ oder als `GuestJump` ohne Zuständigen (siehe `S4_JUMP_TRACE`).
* kernel32 und die anderen Systemaufrufe sind neu implementiert; dass ihre Grenzfälle Windows gleichen, ist also nicht bewiesen.


## Wissenswerte Fallen (vom ursprünglichen Projekt mit Die Siedler IV gefunden)

| Problem | Ursache |
|---|---|
| Gelegentlicher Absturz beim Betreten einer Mehrspielerpartie | `setjmp`/`longjmp` in der Kompressionsbibliothek; der Lifter unterstützt das inzwischen |
| Absturz beim Speichern | Eine Sprungtabelle wurde über echten Code hinweg dekodiert; Blöcke laufen jetzt in bereits dekodierten Code weiter |
| Die LAN-Suche fand nichts | Windows stellt Broadcasts einem UDP-Socket zu, der an eine Unicast-Adresse gebunden ist, Linux nicht |
| Die Kamera sprang beim Rechtsziehen | Das Spiel versetzt den Cursor bei jedem Schritt und liest den Abstand; das Frontend bildet das jetzt nach |
| Das Gelände verschmierte beim Scrollen | Überlappendes `Blt` auf einer Surface kopierte vorwärts statt wie `memmove` |
| Verzögerung und späte Klickgeräusche | Der Mixer blockierte an einer 64-KB-Pipe, während er seine Sperre hielt |
| Video stumm, dann verzerrt | Bink startet den Ton neu, wenn `AIL_sample_buffer_info` einen Wert ungleich null liefert; danach verfälschte ein Übertragsfehler in der 256-Bit-Arithmetik hinter `fsin`/`fcos`/`fpatan` die FFT-Tabellen |
| Speicherzeiten zwei Stunden daneben | `GetLocalTime` lieferte UTC |

## Nicht lokale Sprünge (`setjmp`/`longjmp`)
Eine Partie stürzte zu Beginn gelegentlich mit „a jump to 0x10003757 found no owner“ ab: RTComp verwendet `setjmp`/`longjmp`
(Fehlerbehandlung rund um das Lesen von Dateien), und ein `longjmp` ist ein nicht lokaler Sprung an die Adresse nach `call _setjmp3`. Der
Lifter behandelt Funktionen, die `setjmp` aufrufen (direkt oder über einen Import-Thunk), wie SEH-Funktionen: in `catch_unwind` eingefasst,
mit der Adresse nach dem Aufruf als Block, den ein `GuestJump` fortsetzt.

## Broadcasts in Winsock
Die Siedler IV bindet seine UDP-Sockets an die eigene Adresse und erwartet dort Broadcasts (Verhalten von Windows); der Host bindet
solche Sockets an die Wildcard-Adresse und meldet über `getsockname` die ursprüngliche Adresse. `gethostbyname` für den Namen des eigenen
Rechners liefert die Adresse der Schnittstelle, die nach außen führt (Trick über UDP-Connect, es wird nichts gesendet).

## Zu breite Sprungtabellen und Ortszeit

- Das Speichern stürzte in `memcpy` ab (MSVCRT 0x7801024a): Die Sprungtabelle wird zu breit gelesen, die vom Lifter dekodierten
  unsinnigen Einträge überlappten also den echten Code, und ein Block, der in bereits dekodierten
  Code eines anderen Befehlsstroms lief, endete in `panic!("fell off")`. Der
  Lifter macht eine solche Verbindung jetzt zu einem Blockanfang und erzeugt `pc = next; continue` (alle Module neu geliftet).
- `GetLocalTime` und die Umrechnungen von Dateizeiten lieferten UTC, Speicherzeiten lagen also zwei Stunden daneben.
  Sie verwenden jetzt den UTC-Versatz des Hosts (auch das Bias in `GetTimeZoneInformation`).

Der Lifter beherrscht jetzt auch `fnstenv`, `fldenv`, `fnsave` und `frstor` (die langsamen Wege der MSVCRT für Winkelfunktionen und
`fmod` nutzen sie); das waren die einzigen echten x87-Lücken. Die übrigen Einträge in `gaps.txt`
(`push es`, `pop es`, `les`, `cli`, ...) stammen aus Unsinn, der hinter zu breiten Sprungtabellen dekodiert wurde.

## Tonprüfung ohne Lautsprecher

`S4_AUDIO_DUMP=file.pcm` schreibt das rohe S16 stereo des Mixers (im Takt der Uhr), statt
es abzuspielen (das Frontend spielt inzwischen über SDL3). Ein Lauf von 28 s durch Menümusik und Partiebeginn ergab nicht stillen Ton
(RMS 1000-3300, Spitze etwa 21000 von 32767, kein Übersteuern). Noch nicht von einem Menschen angehört.

## Bildfehler beim Scrollen (überlappendes Blt) und Rechtsziehen

- Das Scrollen der Landschaft kopiert eine Surface mit überlappenden Rechtecken auf sich selbst; `copy_rect`
  kopierte Pixel für Pixel vorwärts, jeder Scrollschritt verschmierte also das Bild (Streifen, falsche Kacheln).
  Es liest jetzt zuerst das Quellrechteck (Verhalten von memmove). Nach der Korrektur sieht ein skriptgesteuertes
  Scrollen aus wie im Original.
- Das Spiel versetzt den Cursor bei jedem Schritt des Rechtsziehens in die Bildschirmmitte (`SetCursorPos(512, 384)`)
  und liest den Abstand des Zeigers davon. Das Frontend wendet jetzt die echte Zeigerbewegung
  relativ zum letzten Sprungziel an (Wayland kann den Zeiger nicht versetzen) und verwirft diesen
  Versatz, wenn alle Tasten losgelassen sind. `S4_INPUT_TRACE` protokolliert die Sprünge.
- Der Ton-Thread hält die Sperre des Mixers nicht mehr, während er in die Ausgabe schreibt (die Pipe blockierte
  und hielt die Miles-Aufrufe des Spiel-Threads auf: sichtbare Verzögerung).

## Video (die originale binkw32.dll, geliftet)

Die `binkw32.dll` von Die Siedler IV wurde wie die anderen Module geliftet; seine `Bink*`-Importe wurden an sie gebunden. Sie brauchte
über die üblichen Shims hinaus: ihre Importe für Fenster/GDI/waveOut (`audio.rs`; waveOut wird abgelehnt, Bink nutzt dann Miles),
echte angehaltene Threads (`CREATE_SUSPENDED` + `ResumeThread`, zwei Arbeits-Threads je Video),
rekursive Windows-Mutexe mit Besitzer, `WaitForMultipleObjects`, eine gemeinsame Uhr für alle
Threads (`QueryPerformanceCounter`/`timeGetTime` galten früher je Thread) und die Miles-API
für Doppelpuffer: `AIL_set_sample_type` (Format), `load_sample_buffer`, `sample_buffer_ready`
(ein freier Puffer oder -1), `minimum_sample_buffer_size`, `register_EOB_callback`, Nutzerdaten je Sample.
Die Wiedergabe beginnt, sobald beide Puffer geladen sind (Bink ruft nie einen Start auf). Falle: Liefert
`AIL_sample_buffer_info` einen Wert ungleich null, startet Bink seinen Ton bei jedem Bild neu (Stille).
Prüfung ohne Lautsprecher: `S4_AUDIO_DUMP`; `S4_MIX_TRACE=1` verfolgt Laden und Verbrauch der Puffer.

Der Ton der Videos war wegen eines x87-Fehlers verzerrt, nicht wegen des Tonwegs: `Big::add` in `s4/x87`
(die 256-Bit-Arithmetik hinter den transzendenten Befehlen) bestimmte den größeren Operanden
durch einen Vergleich der Mantissenglieder vom falschen Ende her, die Argumentreduktion von `fsin`/`fcos`/`fpatan`
war also knapp oberhalb von Vielfachen von pi/2 falsch. Bink baut damit seine FFT-Drehfaktoren auf.
Gefunden wurde das, indem der Ton desselben Videos mit ffmpeg als Referenz dekodiert (nur als Vergleichsmaßstab für Tests) und
Sample für Sample verglichen wurde (`S4_BINK_DUMP=file` schreibt, was Bink an Miles übergibt); nach der
Korrektur ist die Ausgabe bitgleich mit der von ffmpeg. `tools/test_x86.sh` deckt nur die Befehlsformen
der Spielmodule ab; um ein anderes Modul zu prüfen (z. B. binkw32.dll), Fälle neu erzeugen
(`lift cases s4/x86test/src/cases.rs <dll>`) und die Formen für das Ablegen und Holen von Segmentregistern überspringen
(`S4_X86_FROM`/`S4_X86_TO`): Nach der Korrektur weichen nur fprem/fprem1/fptan/fscale/fyl2x/f2xm1 mit
ungültigen Argumenten, fstp m80, die Abbilder von fnsave/fnstenv und das Ablegen der Selektoren ab.
