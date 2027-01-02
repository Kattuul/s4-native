"""Tests des Kerns: python3 -m unittest discover -s s3/launcher/tests -p test_kern.py"""

import ast
import itertools
import os
import platform
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import unittest
from dataclasses import replace
from pathlib import Path
from string import Formatter
from unittest import mock

ORDNER = Path(__file__).resolve().parent
sys.path.insert(0, str(ORDNER.parent))
import englisch
import kern
import sprache
from kern import ORIGINAL, Einstellungen, HdPakete, Lage, Pfade

ATTRAPPE = ORDNER / "attrappe.sh"


def paket(schaden=False, faktor=2) -> bytes:
    punkte = b"\1" * 24
    start = 16 + 40
    eintrag = struct.pack("<IIHHHHhhHHQQ", 5, 9, 1, 0, 0, 0, 0, 0, 2, 2, start, 0)
    kopf = (b"S3HD0001", 1, 0) if faktor == 2 else (b"S3HD0002", 1, faktor)
    return struct.pack("<8sII", *kopf) + eintrag + punkte[: 10 if schaden else 24]


def kacheln() -> bytes:
    return struct.pack("<II", 256, 11) + bytes(11 * 256 * 256 * 4)


def option(a, name):
    return a[a.index(name) + 1]


class Basis(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.t = Path(t.name)
        self.spiel = self.t / "spiel"
        self.spiel.mkdir()
        (self.spiel / "S3.EXE").write_bytes(b"x")
        self.env = {
            "HOME": str(self.t),
            "S3_LAUNCHER_STARTSKRIPT": str(ATTRAPPE),
            "S3_LAUNCHER_PROGRAMM": str(ATTRAPPE),
            "S3_LAUNCHER_SPIEL": str(self.spiel),
        }
        self.p = Pfade.ermitteln(self.t, self.env)

    def hd_ordner(self, name="hd", nummern=kern.HD_DATEIEN):
        o = self.t / name
        o.mkdir()
        for n in nummern:
            (o / f"{n}.s3hd").write_bytes(paket())
        return o


class Startbefehl(Basis):
    def test_original(self):
        self.assertEqual(
            kern.argumente(kern.wirksam(ORIGINAL, True)),
            "--resolution auto --filter none --scale pixelart --display largest --refresh auto".split(),
        )

    def test_jede_kombination_ist_fuer_s3play_gueltig(self):
        janein = (False, True)
        for w in itertools.product(
            janein, janein, janein, janein, janein, janein, janein,
            kern.BILDRATE, kern.FILTER, kern.SKALIERUNG, kern.HD_BODEN, kern.RENDERER,
        ):
            hd_da, hd, breit, maus, namen, nacht, voll, rate, filt, skal, boden, renderer = w
            e = Einstellungen(hd, breit, maus, namen, "primary", voll, rate, filt, skal, boden, tag_nacht=nacht, renderer=renderer)
            a = kern.argumente(kern.wirksam(e, hd_da))
            an = hd and hd_da
            self.assertEqual("--hd" in a, an)
            self.assertEqual("--hd-ground" in a, an)
            if an:
                self.assertEqual(option(a, "--filter"), "none")
                self.assertNotEqual(option(a, "--scale"), "integer")
                self.assertEqual(option(a, "--hd-ground"), boden)
            else:
                self.assertEqual(option(a, "--scale"), skal)
                self.assertEqual(option(a, "--filter"), "none" if skal == "integer" else filt)
            self.assertEqual(option(a, "--resolution"), "1280x720" if breit else "auto")
            self.assertEqual(option(a, "--refresh"), rate)
            self.assertEqual(option(a, "--display"), "primary")
            self.assertEqual("--windowed" in a, not voll)
            self.assertEqual("--slot-names" in a, namen)
            self.assertEqual("--mouse-scroll" in a, maus)
            self.assertEqual("--day-night" in a, nacht)
            # Nur eine Abweichung von auto wird übergeben; die Vorgabe bleibt ohne Option.
            self.assertEqual("--renderer" in a, renderer != "auto")
            if renderer != "auto":
                self.assertEqual(option(a, "--renderer"), renderer)

    def test_fremde_variablen(self):
        basis = {"S3_HD": "1", "S4_SCALE": "integer", "S3_WINDOWED": "1", "S4_FONT": "/f",
                 "S3_HD_DIR": "/alt", "S4_RENDERER": "vulkan", "PATH": "/bin", "LD_LIBRARY_PATH": "/x"}
        self.assertEqual(kern.umgebung(ORIGINAL, Path("/hd"), basis), {"S4_FONT": "/f", "PATH": "/bin"})
        env = kern.umgebung(replace(ORIGINAL, hd=True), Path("/hd"), basis)
        self.assertEqual(env["S3_HD_DIR"], "/hd")
        self.assertEqual(env["SDL_RENDER_DRIVER"], "opengl,vulkan,software")
        self.assertNotIn("S3_HD", env)
        self.assertNotIn("S3_HD_BODEN", env)

    def test_renderer_auswahl(self):
        # auto bleibt ohne Option, damit Startbefehl und HD-Kette unverändert bleiben.
        self.assertNotIn("--renderer", kern.argumente(kern.wirksam(ORIGINAL, True)))
        for r in kern.RENDERER:
            a = kern.argumente(kern.wirksam(replace(ORIGINAL, renderer=r), True))
            if r == "auto":
                self.assertNotIn("--renderer", a)
            else:
                self.assertEqual(option(a, "--renderer"), r)
        # Die HD-Kette bleibt auch bei gewähltem Renderer gesetzt; --renderer hat dort Vorrang.
        env = kern.umgebung(replace(ORIGINAL, hd=True, renderer="vulkan"), Path("/hd"), {})
        self.assertEqual(env["SDL_RENDER_DRIVER"], "opengl,vulkan,software")
        # gpu ist seit AP 3.5 eine gültige Wahl und wird durchgereicht.
        a = kern.argumente(kern.wirksam(replace(ORIGINAL, renderer="gpu"), True))
        self.assertEqual(option(a, "--renderer"), "gpu")
        # Ein unbekannter Wert in der Konfiguration fällt auf die Vorgabe zurück.
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        d.write_text("[launcher]\nrenderer=bogus\n")
        e, hinweise = kern.laden(d)
        self.assertEqual(e, ORIGINAL)
        self.assertEqual(len(hinweise), 1)

    def test_hd_faktor_nur_mit_hd_und_nur_bei_abweichung(self):
        # AP 4K-03: der HD-Faktor wird nur bei HD und nur als Abweichung von der Vorgabe 2
        # übergeben, damit der Vorgabe-Startbefehl unverändert bleibt.
        self.assertNotIn("--hd-factor", kern.argumente(kern.wirksam(ORIGINAL, True)))
        for faktor in kern.HD_FAKTOR:
            e = replace(ORIGINAL, hd=True, hd_faktor=faktor)
            a = kern.argumente(kern.wirksam(e, True))
            if faktor == "2":
                self.assertNotIn("--hd-factor", a)
            else:
                self.assertEqual(option(a, "--hd-factor"), faktor)
        # Ohne HD bleibt der Faktor ohne Option (s3play meldet ihn sonst als wirkungslos).
        a = kern.argumente(kern.wirksam(replace(ORIGINAL, hd_faktor="3"), True))
        self.assertNotIn("--hd-factor", a)
        # Ein unbekannter Wert fällt auf die Vorgabe zurück.
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        d.write_text("[launcher]\nhd_faktor=4\n")
        e, hinweise = kern.laden(d)
        self.assertEqual(e.hd_faktor, "2")
        self.assertEqual(len(hinweise), 1)

    def test_stufen(self):
        self.assertEqual(kern.stufe(ORIGINAL), "original")
        for name, (breit, ausgabe) in kern.STUFEN.items():
            e = replace(ORIGINAL, breitbild=breit, ausgabe=ausgabe)
            self.assertEqual(kern.stufe(e), name)
            self.assertIn(ausgabe, kern.AUSGABE)
            a = kern.argumente(kern.wirksam(e, True))
            self.assertEqual(option(a, "--resolution"), "1280x720" if breit else "auto")
            self.assertEqual("--output" in a, breit)
        self.assertIsNone(kern.stufe(replace(ORIGINAL, breitbild=True)))
        self.assertIsNone(kern.stufe(replace(ORIGINAL, ausgabe="3840x2160")))
        self.assertIn("S3_PRESET", kern.STOERENDE_VARIABLEN)

    def test_hinweis_1080p_auf_groesserem_monitor(self):
        wqhd, hd = kern.Monitor(0, "Acer", 2560, 1440, False), kern.Monitor(1, "Samsung", 1920, 1080, True)
        e = replace(ORIGINAL, breitbild=True, ausgabe="1920x1080")
        for auswahl, soll in (("largest", wqhd), ("primary", None), ("0", wqhd), ("1", None), ("acer", wqhd), ("weg", None)):
            self.assertEqual(kern.zu_klein(replace(e, monitor=auswahl), (wqhd, hd)), soll, auswahl)
        self.assertIsNone(kern.zu_klein(e, ()))
        self.assertIsNone(kern.zu_klein(replace(e, vollbild=False), (wqhd,)))
        self.assertIsNone(kern.zu_klein(replace(e, ausgabe="2560x1440"), (wqhd,)))

    def test_passende_stufe(self):
        for breite, hoehe, soll in (
            (1920, 1080, "1080p"), (1920, 1200, "1080p"), (2560, 1440, "wqhd"), (3440, 1440, "wqhd"),
            (3840, 2160, "4k"), (1280, 1024, "original"), (1366, 768, None),
        ):
            m = (kern.Monitor(0, "Test", breite, hoehe, True),)
            self.assertEqual(kern.passende_stufe(ORIGINAL, m), soll, (breite, hoehe))
            for name, (breit, ausgabe) in kern.STUFEN.items():
                e = replace(ORIGINAL, breitbild=breit, ausgabe=ausgabe)
                zu_gross = breit and int(ausgabe.split("x")[0]) > breite
                self.assertEqual(kern.zu_gross(e, m), m[0] if zu_gross else None, (breite, name))
        self.assertIsNone(kern.passende_stufe(ORIGINAL, ()))
        self.assertIsNone(kern.zu_gross(replace(ORIGINAL, breitbild=True, ausgabe="3840x2160"), ()))

    def test_faktor_der_pakete(self):
        ordner = self.t / "faktoren"
        ordner.mkdir()
        for faktoren in ((2,), (3,), (2, 3)):
            for i, n in enumerate(kern.HD_DATEIEN):
                (ordner / f"{n}.s3hd").write_bytes(paket(faktor=faktoren[i % len(faktoren)]) + bytes(len(faktoren) + faktoren[0]))
            hd = kern.hd_pruefen(ordner)
            self.assertTrue(hd.vollstaendig)
            self.assertEqual(hd.faktoren, faktoren)
        (ordner / "01.s3hd").write_bytes(paket(faktor=0))
        self.assertEqual(kern.hd_pruefen(ordner).beschaedigt, ("01",), "Faktor 0 ist ungültig")

    def test_ausgabe_nur_bei_abweichung(self):
        # AP 4K-03: die Ausgabegröße wird nur als Abweichung von auto übergeben.
        self.assertNotIn("--output", kern.argumente(kern.wirksam(ORIGINAL, True)))
        for ausgabe in kern.AUSGABE:
            a = kern.argumente(kern.wirksam(replace(ORIGINAL, ausgabe=ausgabe), True))
            if ausgabe == "auto":
                self.assertNotIn("--output", a)
            else:
                self.assertEqual(option(a, "--output"), ausgabe)
        # Ein unbekannter Wert fällt auf die Vorgabe zurück.
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        d.write_text("[launcher]\nausgabe=8k\n")
        e, hinweise = kern.laden(d)
        self.assertEqual(e.ausgabe, "auto")
        self.assertEqual(len(hinweise), 1)

    def test_hd_faktor_und_ausgabe_werden_aus_der_umgebung_ferngehalten(self):
        # Wie alle S3_*/S4_*-Variablen filtert umgebung() auch S3_HD_FACTOR und S4_OUTPUT;
        # der Launcher gibt seine eigenen Einstellungen als Optionen durch (siehe oben).
        basis = {"S3_HD_FACTOR": "3", "S4_OUTPUT": "3840x2160", "PATH": "/bin"}
        env = kern.umgebung(replace(ORIGINAL, hd=True, hd_faktor="3", ausgabe="3840x2160"), Path("/hd"), basis)
        self.assertNotIn("S3_HD_FACTOR", env)
        self.assertNotIn("S4_OUTPUT", env)
        self.assertEqual(env["PATH"], "/bin")
        # Und sie stehen in der Liste, die der kopierte Startbefehl ausdrücklich abstellt.
        self.assertIn("S3_HD_FACTOR", kern.STOERENDE_VARIABLEN)
        self.assertIn("S4_OUTPUT", kern.STOERENDE_VARIABLEN)

    def test_bodendatei_nur_mit_hd(self):
        basis = {"S3_HD_BODEN": "/alt"}
        for boden in kern.HD_BODEN:
            e = replace(ORIGINAL, hd=True, hd_boden=boden)
            self.assertEqual(kern.umgebung(e, Path("/hd"), basis, Path("/k"))["S3_HD_BODEN"], "/k")
            self.assertIn("S3_HD_BODEN=/k ", kern.befehl_text(e, self.p, None, Path("/hd"), "/h", Path("/k")))
        self.assertEqual(kern.umgebung(ORIGINAL, Path("/hd"), basis, Path("/k")), {})
        self.assertNotIn("S3_HD_BODEN", kern.befehl_text(ORIGINAL, self.p, None, Path("/hd"), "/h", Path("/k")))

    def test_neuer_boden_ohne_datei_wird_weich(self):
        e = replace(ORIGINAL, hd=True, hd_boden="eigen")
        self.assertEqual(option(kern.argumente(kern.wirksam(e, True)), "--hd-ground"), "eigen")
        self.assertEqual(option(kern.argumente(kern.wirksam(e, True, boden_da=False)), "--hd-ground"), "soft")
        hart = replace(e, hd_boden="hard")
        self.assertEqual(kern.wirksam(hart, True, boden_da=False).hd_boden, "hard")

    def test_spielordner_steht_am_ende(self):
        self.assertEqual(kern.befehl(ORIGINAL, self.p, Path("/a b"))[-1], "/a b")

    def test_text_zum_kopieren(self):
        p = replace(self.p, skript=self.t / 'Spiel "$x`' / "s3-starten.sh")
        e = replace(ORIGINAL, hd=True, monitor="Beispiel 27\"")
        text = kern.befehl_text(e, p, self.spiel, self.t / "hd", str(self.t))
        self.assertNotIn(str(self.t), text)
        teile = subprocess.run(
            ["bash", "-c", f"for x in {text}; do printf '%s\\0' \"$x\"; done"],
            env={"HOME": str(self.t)}, capture_output=True, text=True, check=True,
        ).stdout.split("\0")[:-1]
        ab = teile.index(f"S3_HD_DIR={self.t}/hd")
        self.assertEqual(teile[ab + 2:], kern.befehl(e, p, self.spiel))

    def test_kopierter_befehl_trotz_gesetzter_variablen(self):
        stoerend = {v: "1" for v in kern.STOERENDE_VARIABLEN}
        ziel = self.t / "kopiert"
        text = kern.befehl_text(ORIGINAL, replace(self.p, skript=ATTRAPPE), self.spiel, None, str(self.t))
        subprocess.run(["bash", "-c", text], check=True, capture_output=True,
                       env={"PATH": os.environ["PATH"], "HOME": str(self.t), "ATTRAPPE_ZIEL": str(ziel), **stoerend})
        self.assertEqual(ziel.read_text().splitlines(), [*kern.argumente(ORIGINAL), str(self.spiel)])
        umgebung = {z.partition("=")[0] for z in Path(f"{ziel}.env").read_text().splitlines()}
        self.assertFalse(umgebung & stoerend.keys())


class Konfiguration(Basis):
    def test_ohne_datei_original_ohne_hinweis(self):
        self.assertEqual(kern.laden(self.p.einstellungen), (ORIGINAL, []))
        self.assertFalse(self.p.einstellungen.parent.exists())

    def test_hin_und_zurueck(self):
        e = Einstellungen(True, True, True, True, 'Beispiel 27" %x', False, "60", "hq2x", "linear", "hard", "/hd ü", "/s", True, "en", renderer="vulkan")
        kern.speichern(self.p.einstellungen, e)
        self.assertEqual(kern.laden(self.p.einstellungen), (e, []))
        self.assertEqual([x.name for x in self.p.einstellungen.parent.iterdir()], ["s3-launcher.conf"])

    def test_kaputte_dateien(self):
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        for inhalt in (b"", b"\xff\xfe\x00", "hd = jä".encode("latin-1"), b"[launcher", b"[launcher]\nhd=ja\nhd=ja",
                       b"[anders]\nx=1", b"\0" * 99):
            d.write_bytes(inhalt)
            e, hinweise = kern.laden(d)
            self.assertEqual(e, ORIGINAL)
            self.assertEqual(len(hinweise), 1, inhalt)
        d.unlink()
        d.mkdir()
        self.assertEqual(kern.laden(d)[0], ORIGINAL)

    def test_unbekannte_werte_geben_hinweise(self):
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        d.write_text("[launcher]\nhd=ja\nfilter=xbr\nmaus=1\nneu=5\nmonitor=list\nhd_ordner=relativ\n")
        e, hinweise = kern.laden(d)
        self.assertEqual(e, replace(ORIGINAL, hd=True))
        self.assertEqual(len(hinweise), 5)
        self.assertIn("xbr", hinweise[0])

    def test_sichern(self):
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        d.write_text("kaputt")
        self.assertEqual(kern.sichern(d).read_text(), "kaputt")
        self.assertFalse(d.exists())


class Sprache(Basis):
    def setUp(self):
        super().setUp()
        umgebung = mock.patch.dict(os.environ)
        umgebung.start()
        self.addCleanup(umgebung.stop)
        self.addCleanup(sprache.einstellen, "de")

    def test_sprache_des_systems(self):
        # Dieselben Fälle wie in s3/play/src/lang.rs.
        for variablen, soll in (
            ("", "de"),
            ("LANG=C.UTF-8", "de"),
            ("LANG=POSIX", "de"),
            ("LANG=de_DE.UTF-8", "de"),
            ("LANG=de_AT@euro", "de"),
            ("LANG=en_US.UTF-8", "en"),
            ("LANG=fr_FR.UTF-8", "en"),
            ("LANG=de_DE.UTF-8 LC_MESSAGES=en_GB.UTF-8", "en"),
            ("LANG=en_US.UTF-8 LC_MESSAGES= LC_ALL=de_DE.UTF-8", "de"),
            ("LANG=en_US.UTF-8 LANGUAGE=de", "de"),
            ("LANG=fr_FR.UTF-8 LANGUAGE=fr:de:en", "de"),
            ("LANG=C LANGUAGE=en", "de"),
            ("LANG=de_DE.UTF-8 S3_LANG=en", "en"),
            ("LANG=en_US.UTF-8 S3_LANG=auto", "en"),
        ):
            env = dict(v.split("=", 1) for v in variablen.split())
            self.assertEqual(sprache.aus_umgebung(env), soll, variablen)

    def test_wahl_geht_vor(self):
        for wahl in ("en", "de"):
            self.assertEqual(sprache.einstellen(wahl), wahl)
            self.assertEqual(os.environ["LANGUAGE"], wahl)

    def test_wahl_erreicht_s3play(self):
        self.assertNotIn("S3_LANG", kern.umgebung(ORIGINAL, None, {}))
        self.assertEqual(kern.umgebung(ORIGINAL, None, {"S3_LANG": "en"})["S3_LANG"], "en")
        e = replace(ORIGINAL, sprache="de")
        self.assertEqual(kern.umgebung(e, None, {"S3_LANG": "en"})["S3_LANG"], "de")
        self.assertIn(" S3_LANG=de ", kern.befehl_text(e, self.p, None, None, "/h"))
        # Ein älteres s3play würde die Option ablehnen.
        self.assertNotIn("--lang", kern.argumente(e))

    def test_jeder_text_ist_uebersetzt(self):
        texte = set()
        for datei in ("kern.py", "oberflaeche.py", "start.py"):
            for n in ast.walk(ast.parse((ORDNER.parent / datei).read_text())):
                if isinstance(n, ast.Call) and getattr(n.func, "id", "") in ("tr", "merken"):
                    if isinstance(n.args[0], ast.Constant):
                        texte.add(n.args[0].value)
        self.assertEqual(texte - englisch.TEXTE.keys(), set(), "ohne Übersetzung")
        self.assertEqual(englisch.TEXTE.keys() - texte, set(), "nicht mehr verwendet")
        felder = lambda text: sorted(f for _, f, _, _ in Formatter().parse(text) if f)
        for de, en in englisch.TEXTE.items():
            self.assertEqual(felder(de), felder(en), de)
            self.assertEqual("_" in de, "_" in en, de)

    def test_hinweise_auf_englisch(self):
        d = self.p.einstellungen
        d.parent.mkdir(parents=True)
        d.write_text("[launcher]\nfilter=xbr {x}\nsprache=fr\n")
        sprache.einstellen("en")
        e, hinweise = kern.laden(d)
        self.assertEqual(e, ORIGINAL)
        self.assertEqual(hinweise[0], "Unknown value “xbr {x}” for “filter”. The default applies.")


class Monitore(unittest.TestCase):
    def test_gleiche_namen_per_index(self):
        m = kern.monitore_lesen(
            'display 0: Beispiel Technologies 27"    2560x1440 at 1920+0 (primary)\n'
            "display 1: Dell                     1920x1080 at 0+0 \n"
            "display 2: Dell                     1920x1080 at -1920+-5 \n"
            "display 3: Dell U27                 3840x2160 at 0+0 \nUnsinn\n"
            "display 4:                          800x600 at 0+0 \n"
        )
        self.assertEqual([x.auswahl for x in m], ['Beispiel Technologies 27"', "1", "2", "Dell U27", "4"])
        self.assertTrue(m[0].haupt)
        self.assertNotEqual(m[1].anzeigename, m[2].anzeigename)

    def test_geraetedaten(self):
        m = kern.monitore_lesen(
            "display 0: Acer  2560x1440 at 1920+0 (primary)\n"
            "display 1: Dell  1920x1080 at 0+0 \n"
            "display 2: Dell  1920x1080 at -1920+-5 \n"
            "display 3: Neu  800x600 at 9000+0 \n"
        )
        raten = [
            ("Dell", -1920, -5, 143856, "U27"), ("Dell", 0, 0, 59940, "U24"), ("Acer", 1, 1, 74994, "Acer VG270U"),
        ]
        self.assertEqual([x.hz for x in kern.geraetedaten_zuordnen(m, raten)], [75, 60, 144, None])
        self.assertEqual(
            [x.anzeigename for x in kern.geraetedaten_zuordnen(m, raten)], ["Acer VG270U", "2: U24", "3: U27", "Neu"]
        )
        # Ohne Modell oder bei zweimal demselben Modell gilt der Name aus s3play.
        m2 = kern.monitore_lesen('display 0: LG 24"  1920x1080 at 0+0 \ndisplay 1: LG 27"  1920x1080 at 1920+0 ')
        for modell in ("", "LG HD"):
            geraete = [('LG 24"', 0, 0, 60000, modell), ('LG 27"', 1920, 0, 60000, modell)]
            self.assertEqual([x.anzeigename for x in kern.geraetedaten_zuordnen(m2, geraete)], ['LG 24"', 'LG 27"'])
        self.assertEqual([x.hz for x in kern.geraetedaten_zuordnen(m, [])], [None] * 4)
        # GTK meldet 0, wenn die Bildrate unbekannt ist; fremde Namen entscheidet die Lage.
        self.assertEqual(
            [x.hz for x in kern.geraetedaten_zuordnen(m, [("Acer", 1920, 0, 0, ""), ("DP-1", 9000, 0, 120000, "")])],
            [None, None, None, 120],
        )

    def test_spielmonitor_wie_s3play(self):
        a, b = kern.Monitor(0, "A", 1920, 1080, False), kern.Monitor(1, "B", 1920, 1080, False)
        self.assertEqual(kern.spielmonitor("largest", (a, b)), b)
        self.assertEqual(kern.spielmonitor("primary", (a, b)), a)
        self.assertEqual(kern.spielmonitor("primary", (a, replace(b, haupt=True))).name, "B")

    def test_abgezogener_monitor(self):
        m = kern.monitore_lesen("display 0: Beispiel  2560x1440 at 0+0 (primary)")
        for auswahl, da in (("Beispiel", True), ("Dell", False), ("0", True), ("1", False), ("primary", True)):
            self.assertEqual(kern.monitor_angeschlossen(auswahl, m), da)
            self.assertEqual(kern.wirksam(replace(ORIGINAL, monitor=auswahl), False, m).monitor,
                             auswahl if da else "largest")
        self.assertEqual(kern.wirksam(replace(ORIGINAL, monitor="Dell"), False).monitor, "Dell")

    def test_erkennen(self):
        self.assertEqual(kern.monitore_erkennen(ATTRAPPE)[0].name, "Testmonitor")
        self.assertEqual(kern.monitore_erkennen(Path("/fehlt")), [])


class Dateien(Basis):
    def test_hd_suche(self):
        self.assertIsNone(kern.hd_suchen("", self.p.hd_orte))
        (self.t / ".local/share/s3-native").mkdir(parents=True)
        fest = self.hd_ordner(".local/share/s3-native/hd")
        self.assertEqual(kern.hd_suchen("/fehlt", self.p.hd_orte).ordner, fest)
        variable = self.hd_ordner("variable")
        orte = Pfade.ermitteln(self.t, {**self.env, "S3_HD_DIR": str(variable)}).hd_orte
        self.assertEqual(kern.hd_suchen("", orte).ordner, variable)
        eigen = self.hd_ordner("eigen")
        gefunden = kern.hd_suchen(str(eigen), self.p.hd_orte)
        self.assertEqual(gefunden.ordner, eigen)
        self.assertTrue(gefunden.vollstaendig)

    def test_hd_unterordner(self):
        ort = self.p.hd_orte[0]
        ort.mkdir(parents=True)
        (ort / "leer").mkdir()
        neu = self.hd_ordner(ort / "neu")
        alt = self.hd_ordner("alt")
        (ort / "bisher").symlink_to(alt)
        self.assertEqual(kern.hd_auswahl(self.p.hd_orte), [ort / "bisher", neu])
        self.assertEqual(kern.hd_suchen("", self.p.hd_orte).ordner, ort / "bisher")
        lage = kern.lage_pruefen(replace(ORIGINAL, hd_ordner=str(neu)), self.p)
        self.assertEqual((lage.hd.ordner, lage.hd_auswahl), (neu, (ort / "bisher", neu)))

    def test_bodendatei(self):
        d = self.p.boden
        self.assertEqual(d, self.t / ".local/share/s3-native/hd/ground.bin")
        self.assertIsNone(kern.lage_pruefen(ORIGINAL, self.p).boden)
        d.parent.mkdir(parents=True)
        gut = kacheln()
        for inhalt, brauchbar in ((b"", False), (gut[:-1], False), (gut + b"x", False),
                                  (b"\0" * len(gut), False), (gut, True)):
            d.write_bytes(inhalt)
            self.assertEqual(kern.lage_pruefen(ORIGINAL, self.p).boden, d if brauchbar else None)
        anders = Pfade.ermitteln(self.t, {**self.env, "S3_HD_BODEN": "/anders.bin"})
        self.assertEqual(anders.boden, Path("/anders.bin"))

    def test_hd_unvollstaendig(self):
        o = self.hd_ordner(nummern=("01", "02", "03", "04"))
        (o / "02.s3hd").write_bytes(paket(schaden=True))
        (o / "03.s3hd").write_bytes(b"S3HD0001\xff\xff\xff\xff" + b"\0" * 9)
        (o / "04.s3hd").write_bytes(b"")
        h = kern.hd_pruefen(o)
        self.assertEqual(h.beschaedigt, ("02", "03", "04"))
        self.assertEqual(len(h.fehlend), 22)
        self.assertFalse(h.vollstaendig)
        (o / "01.s3hd").unlink()
        self.assertIsNone(kern.hd_pruefen(o))

    def test_bewegter_schatten_ist_unbeschaedigt(self):
        """Weitere Bilder eines bewegten Schattens (Art ab 0x80) haben wie jeder Schatten ein Byte je Punkt."""
        d = self.t / "13.s3hd"
        eintrag = struct.pack("<IIHHHHhhHHQQ", 5, 0, 0x81, 0, 0, 0, 0, 0, 2, 2, 56, 0)
        for laenge, faktor in ((4, 2), (3, 0)):
            d.write_bytes(struct.pack("<8sII", b"S3HD0001", 1, 0) + eintrag + bytes(laenge))
            self.assertEqual(kern._paket_faktor(str(d), d.stat().st_size, laenge), faktor)

    def test_lage(self):
        lage = kern.lage_pruefen(ORIGINAL, self.p)
        self.assertTrue(lage.startbereit)
        self.assertFalse(lage.exe_bekannt)
        self.assertIsNone(lage.hd)
        (self.spiel / "S3.EXE").unlink()
        self.assertFalse(kern.lage_pruefen(ORIGINAL, self.p).startbereit)
        anders = self.t / "anders"
        anders.mkdir()
        (anders / "S3.EXE").touch()
        lage = kern.lage_pruefen(replace(ORIGINAL, spielordner=str(anders)), self.p)
        self.assertEqual(lage.spiel, anders)
        self.assertFalse(kern.lage_pruefen(ORIGINAL, replace(self.p, programm=self.t / "x")).programm)


class Repository(Basis):
    """Startskript und Programmsuche in einem nachgestellten Klon."""

    def setUp(self):
        super().setUp()
        self.klon = self.t / "ein Klon"
        self.skript = self.klon / "s3/launcher/s3-starten.sh"
        self.skript.parent.mkdir(parents=True)
        shutil.copy(ORDNER.parent / "s3-starten.sh", self.skript)

    def bauen(self, ort):
        ziel = self.klon / "target" / ort / "s3play"
        ziel.parent.mkdir(parents=True)
        shutil.copy(ATTRAPPE, ziel)
        return ziel

    def skript_starten(self, *argumente, **env):
        ziel = self.t / "ziel"
        ziel.unlink(missing_ok=True)
        r = subprocess.run(
            ["bash", str(self.skript), *argumente], capture_output=True, text=True,
            env={"HOME": str(self.t), "PATH": os.environ["PATH"], "ATTRAPPE_ZIEL": str(ziel), **env},
        )
        if not ziel.exists():
            return r, [], {}
        zeilen = Path(f"{ziel}.env").read_text().splitlines()
        return r, ziel.read_text().splitlines(), dict(z.partition("=")[::2] for z in zeilen)

    def test_pfade_ohne_variablen(self):
        p = Pfade.ermitteln(self.klon, {"HOME": str(self.t)})
        self.assertEqual(p.skript, self.skript)
        self.assertIsNone(p.spiel)
        lage = kern.lage_pruefen(ORIGINAL, p)
        self.assertFalse(lage.programm or lage.startbereit)
        lage = kern.lage_pruefen(replace(ORIGINAL, spielordner=str(self.spiel)), p)
        self.assertEqual(lage.spiel, self.spiel)

    def test_skript_und_launcher_finden_dasselbe_programm(self):
        r, _, _ = self.skript_starten(str(self.spiel))
        self.assertEqual(r.returncode, 127)
        self.assertIn("s3/README.md", r.stderr)
        self.assertIn("s3/README.en.md", r.stderr)
        for ort in ("release", f"{platform.machine()}-unknown-linux-gnu/release"):
            gebaut = self.bauen(ort)
            self.assertEqual(kern.programm_suchen(self.klon), gebaut)
            _, _, env = self.skript_starten(str(self.spiel))
            self.assertIn(str(gebaut), env["ATTRAPPE_SELBST"])
        # Die neueste Fassung gilt, egal an welchem Ort sie liegt.
        for neu, alt in ((0, 1), (1, 0)):
            orte = [self.klon / "target" / o / "s3play"
                    for o in ("release", f"{platform.machine()}-unknown-linux-gnu/release")]
            os.utime(orte[alt], (1_000_000, 1_000_000))
            os.utime(orte[neu], (2_000_000, 2_000_000))
            self.assertEqual(kern.programm_suchen(self.klon), orte[neu])
            _, _, env = self.skript_starten(str(self.spiel))
            self.assertIn(str(orte[neu]), env["ATTRAPPE_SELBST"])

    def test_spielordner_und_optionen(self):
        self.bauen("release")
        self.assertEqual(self.skript_starten("--hd", "/a b")[1], ["--hd", "/a b"])
        self.assertEqual(self.skript_starten("--hd", S3_LAUNCHER_SPIEL="/a b")[1], ["/a b", "--hd"])
        # s3play nimmt den letzten Ordner.
        self.assertEqual(self.skript_starten("/neu", S3_LAUNCHER_SPIEL="/alt")[1], ["/alt", "/neu"])

    def test_relative_pfade_in_variablen(self):
        """Der Start wechselt den Ordner; angegebene Pfade gelten ab dem Aufrufort."""
        self.bauen("release")
        ziel = self.t / "ziel"
        umgebung = {
            "HOME": str(self.t), "PATH": os.environ["PATH"], "ATTRAPPE_ZIEL": str(ziel), "S4_FONT": "schrift.ttf",
            "S3_LAUNCHER_PROGRAMM": "target/release/s3play", "S3_LAUNCHER_SPIEL": "../spiel",
            "S3_LAUNCHER_STARTSKRIPT": "s3/launcher/s3-starten.sh",
        }
        vorher = os.getcwd()
        self.addCleanup(os.chdir, vorher)
        os.chdir(self.klon)
        with mock.patch.dict(os.environ, umgebung, clear=True):
            p = Pfade.ermitteln(self.klon)
            self.assertEqual(kern.starten(ORIGINAL, p, kern.lage_pruefen(ORIGINAL, p)).warten(), 0)
            text = kern.befehl_text(ORIGINAL, p, p.spiel, None)
        env = Path(f"{ziel}.env").read_text().splitlines()
        self.assertIn(f"S4_FONT={self.klon}/schrift.ttf", env)
        ziel.unlink()
        os.chdir("/")
        subprocess.run(["bash", "-c", text], check=True, capture_output=True,
                       env={"HOME": str(self.t), "PATH": os.environ["PATH"], "ATTRAPPE_ZIEL": str(ziel)})
        self.assertTrue(ziel.exists())

    def test_schriftordner(self):
        self.bauen("release")
        self.assertNotIn("S4_BITMAP_FONT_DIR", self.skript_starten()[2])
        gemeinsam = self.t / ".local/share/Steam/steamapps/common"
        (gemeinsam / "Proton 8.0/files/share/wine/fonts").mkdir(parents=True)
        self.assertNotIn("S4_BITMAP_FONT_DIR", self.skript_starten()[2])
        schrift = gemeinsam / "Proton 99.0/files/share/wine/fonts"
        schrift.mkdir(parents=True)
        (schrift / "sserife.fon").touch()
        self.assertEqual(self.skript_starten()[2]["S4_BITMAP_FONT_DIR"], str(schrift))
        self.assertEqual(self.skript_starten(S4_BITMAP_FONT_DIR="/x")[2]["S4_BITMAP_FONT_DIR"], "/x")

    def test_anderes_programm(self):
        anderes = self.t / "s3play"
        shutil.copy(ATTRAPPE, anderes)
        _, _, env = self.skript_starten(S3_LAUNCHER_PROGRAMM=str(anderes))
        self.assertEqual(env["ATTRAPPE_SELBST"], str(anderes))
        self.assertIn("S3_LAUNCHER_PROGRAMM", kern.umgebung(ORIGINAL, None, {"S3_LAUNCHER_PROGRAMM": "/x"}))


class Spiel(Basis):
    def start(self, e=ORIGINAL, lage=None, **attrappe):
        lage = lage or Lage(True, self.spiel)
        with mock.patch.dict(os.environ, {f"ATTRAPPE_{k}": str(v) for k, v in attrappe.items()}):
            lauf = kern.starten(e, self.p, lage)
        self.addCleanup(lambda: lauf.prozess.poll() is None and lauf.prozess.kill())
        return lauf

    def test_normales_ende_und_argumente(self):
        ziel = self.t / "ziel"
        hd = HdPakete(Path("/hd"))
        with mock.patch.dict(os.environ, {"S3_HD_GROUND": "hard", "S4_SCALE": "integer"}):
            lauf = self.start(replace(ORIGINAL, hd=True), Lage(True, self.spiel, hd=hd), ZIEL=ziel)
        self.assertEqual(lauf.warten(), 0)
        self.assertFalse(lauf.abgestuerzt)
        self.assertEqual(ziel.read_text().splitlines(), [*kern.argumente(replace(ORIGINAL, hd=True)), str(self.spiel)])
        env = Path(f"{ziel}.env").read_text().splitlines()
        self.assertIn("S3_HD_DIR=/hd", env)
        self.assertFalse([z for z in env if z.startswith(("S3_HD_GROUND", "S4_SCALE"))])

    def test_abstuerze(self):
        for attrappe in ({"CODE": 101}, {"SIGNAL": "SEGV"}, {"MELDUNG": "the game stopped: x"},
                         {"MELDUNG": "a jump to 0x4b34d1 found no owner"},
                         {"MELDUNG": "das Spiel ist stehen geblieben: x"},
                         {"MELDUNG": "ein Sprung nach 0x4b34d1 fand kein Ziel"}):
            lauf = self.start(**attrappe)
            lauf.warten()
            self.assertTrue(lauf.abgestuerzt, attrappe)
        lauf = self.start()
        lauf.warten()
        self.assertFalse(lauf.abgestuerzt, "alter Absturz im Protokoll zählt nicht")

    def test_doppelstart(self):
        self.assertFalse(kern.spiel_laeuft(self.p))
        lauf = self.start(DAUER=1)
        self.assertTrue(kern.spiel_laeuft(self.p))
        with self.assertRaises(kern.SpielLaeuft):
            self.start()
        lauf.warten()
        self.assertFalse(kern.spiel_laeuft(self.p))

    def test_spiel_ueberlebt_den_launcher(self):
        fertig = self.t / "fertig"
        code = (
            "import sys,os,time; sys.path.insert(0, sys.argv[1]); import kern; from pathlib import Path\n"
            "p = kern.Pfade.ermitteln(Path('/')); kern.starten(kern.ORIGINAL, p, kern.Lage(True, p.spiel))\n"
            "print('da', flush=True); time.sleep(30)"
        )
        env = {**os.environ, **self.env, "ATTRAPPE_DAUER": "1", "ATTRAPPE_FERTIG": str(fertig)}
        for x in ("XDG_STATE_HOME", "XDG_CONFIG_HOME"):
            env.pop(x, None)
        launcher = subprocess.Popen([sys.executable, "-c", code, str(ORDNER.parent)], env=env,
                                    stdout=subprocess.PIPE, start_new_session=True)
        launcher.stdout.readline()
        os.killpg(launcher.pid, signal.SIGKILL)
        launcher.wait()
        launcher.stdout.close()
        self.assertTrue(kern.spiel_laeuft(self.p), "Sperre gilt ohne Launcher weiter")
        ende = time.time() + 5
        while not fertig.exists() and time.time() < ende:
            time.sleep(0.05)
        self.assertTrue(fertig.exists())

    def test_laufendes_programm_ohne_sperre(self):
        schlaf = Path(os.path.realpath("/usr/bin/sleep"))
        p = subprocess.Popen([str(schlaf), "5"])
        try:
            time.sleep(0.1)
            self.assertTrue(kern._programm_laeuft(schlaf))
        finally:
            p.kill()
            p.wait()

    def test_ohne_schreibbares_protokoll(self):
        self.p = replace(self.p, protokoll=Path("/proc/nein/log"))
        lauf = self.start(MELDUNG="the game stopped: x")
        self.assertEqual(lauf.warten(), 0)
        self.assertFalse(lauf.mit_protokoll)

    def test_protokoll_kuerzen_waehrend_das_spiel_schreibt(self):
        d = self.t / "log"
        with d.open("ab") as spiel:
            for i in range(1000):
                spiel.write(b"zeile %d\n" % i)
            spiel.flush()
            kern.protokoll_kuerzen(d, 5000, 1000)
            spiel.write(b"danach\n")
        zeilen = d.read_bytes().splitlines()
        self.assertLess(d.stat().st_size, 1010)
        self.assertEqual(zeilen[-2:], [b"zeile 999", b"danach"])
        self.assertTrue(zeilen[0].startswith(b"zeile "))


if __name__ == "__main__":
    unittest.main()
