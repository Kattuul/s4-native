"""Oberflächentest mit Attrappe, siehe oberflaechentest.sh.

FOTOS=<Ordner> legt zusätzlich Bildschirmfotos ab.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

ORDNER = Path(__file__).resolve().parent
sys.path[:0] = [str(ORDNER.parent), str(ORDNER)]
import kern
import oberflaeche
import sprache
from gi.repository import Adw, GLib, GdkPixbuf, Gio, Graphene, Gtk
from test_kern import ATTRAPPE, kacheln, paket

FOTOS = os.environ.get("FOTOS")


def lauf_schleife(bedingung=lambda: False, dauer=6.0) -> bool:
    ende = time.monotonic() + dauer
    schleife = GLib.MainContext.default()
    while time.monotonic() < ende:
        while schleife.pending():
            schleife.iteration(False)
        if bedingung():
            return True
        time.sleep(0.005)
    return False


def kinder(widget):
    kind = widget.get_first_child()
    while kind:
        yield kind
        yield from kinder(kind)
        kind = kind.get_next_sibling()


class App(oberflaeche.Launcher):
    __gtype_name__ = "S3TestLauncher"
    beendet = False

    def quit(self):
        self.beendet = True


def _helligkeit(bild, x, y):
    """Relative Leuchtdichte eines Bildpunkts nach WCAG."""
    stelle = int(y) * bild.get_rowstride() + int(x) * bild.get_n_channels()
    werte = [c / 255 for c in bild.get_pixels()[stelle:stelle + 3]]
    r, g, b = (c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in werte)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


class Oberflaeche(unittest.TestCase):
    app = None

    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.t = Path(t.name)
        spiel = self.t / "Spiele/Siedler III"
        spiel.mkdir(parents=True)
        (spiel / "S3.EXE").touch()
        skript = self.t / "Siedler-Linux/s3-starten.sh"
        skript.parent.mkdir()
        shutil.copy(ATTRAPPE, skript)
        env = {
            "HOME": str(self.t), "S3_LAUNCHER_STARTSKRIPT": str(skript),
            "S3_LAUNCHER_PROGRAMM": str(ATTRAPPE), "S3_LAUNCHER_SPIEL": str(spiel),
        }
        self.p = kern.Pfade.ermitteln(self.t, env)
        self.hd = self.p.hd_orte[0]
        self.hd.mkdir(parents=True)
        for n in kern.HD_DATEIEN:
            (self.hd / f"{n}.s3hd").write_bytes(paket())
        umgebung = mock.patch.dict(os.environ, {"HOME": str(self.t)})
        umgebung.start()
        self.addCleanup(umgebung.stop)
        # Die Tests vergleichen deutsche Texte, egal wie das System eingestellt ist.
        system = mock.patch.dict(sprache._SYSTEM, {"S3_LANG": "de"})
        system.start()
        self.addCleanup(system.stop)
        exe = mock.patch.object(kern, "exe_bekannt", lambda _o: True)
        exe.start()
        self.addCleanup(exe.stop)

    def oeffnen(self, warten=True) -> oberflaeche.Fenster:
        # Je Prozess lässt sich nur eine Anwendung anmelden.
        cls = type(self)
        if cls.app is None:
            cls.app = App(self.p, Gio.ApplicationFlags.NON_UNIQUE)
            cls.app.register()
        self.app.pfade, self.app.fenster, self.app.beendet = self.p, None, False
        self.app.activate()
        f = self.app.fenster
        self.addCleanup(lauf_schleife, lambda: not (f._prueft or f.lauf or f.startet))
        self.addCleanup(f.destroy)
        if warten:
            self.assertTrue(lauf_schleife(lambda: f.lage and f.monitore_bekannt and not f._prueft))
        return f

    def attrappe(self, **werte):
        p = mock.patch.dict(os.environ, {f"ATTRAPPE_{k}": str(v) for k, v in werte.items()})
        p.start()
        self.addCleanup(p.stop)

    def gespeichert(self):
        return kern.laden(self.p.einstellungen)[0]

    def foto(self, name):
        if not FOTOS:
            return
        lauf_schleife(dauer=0.9)
        self._zeichnen(f"{FOTOS}/{name}.png")

    def _zeichnen(self, datei, teil=None):
        f = self.app.fenster
        bild = Gtk.WidgetPaintable.new(teil or f)
        b, h = (bild.get_intrinsic_width(), bild.get_intrinsic_height()) if teil else (f.get_width(), f.get_height())
        s = Gtk.Snapshot()
        bild.snapshot(s, b, h)
        textur = f.get_renderer().render_texture(s.to_node(), Graphene.Rect().init(0, 0, b, h))
        textur.save_to_png(str(datei))

    def test_erster_start_ist_original(self):
        f = self.oeffnen()
        self.assertTrue(f.original.knopf.get_active())
        self.assertTrue(f.stufen["original"].knopf.get_active())
        self.assertTrue(f.vollbild.get_active())
        self.assertFalse(f.maus.get_active() or f.namen.get_active() or f.tag_nacht.get_active())
        self.assertEqual(f.status.get_label(), "")
        self.assertTrue(f.startknopf.get_sensitive())
        self.assertIs(f.get_default_widget(), f.startknopf)
        self.assertFalse(self.p.einstellungen.exists(), "Öffnen allein speichert nichts")
        self.assertFalse(f.hinweis.get_visible() or f.fehlt.get_visible() or f.absturz.get_visible())

    def test_umstellen_speichert_sofort(self):
        f = self.oeffnen()
        f.filter.set_selected(2)
        f.skalierung.set_selected(1)
        f.hd.knopf.set_active(True)
        f.stufen["wqhd"].knopf.set_active(True)
        f.maus.set_active(True)
        f.namen.set_active(True)
        f.tag_nacht.set_active(True)
        f.vollbild.set_active(False)
        e = self.gespeichert()
        self.assertEqual(
            e, kern.Einstellungen(
                True, True, True, True, "largest", False, "auto", "hq2x", "linear", tag_nacht=True, ausgabe="2560x1440"
            )
        )
        self.assertFalse(f.filter.get_sensitive())
        self.assertEqual(f.filter.get_selected(), 0)
        self.assertEqual(f.skalierung.get_model().get_n_items(), 3)
        self.assertIn("--hd", f.befehl_zeile.get_subtitle())
        self.assertNotIn(str(self.t), f.befehl_zeile.get_subtitle())
        f.original.knopf.set_active(True)
        self.assertEqual(f.filter.get_selected(), 2, "die Wahl kehrt zurück")
        f.skalierung.set_selected(3)
        self.assertFalse(f.filter.get_sensitive())
        self.assertIn("--scale integer", f.befehl_zeile.get_subtitle())
        f._zuruecksetzen()
        self.assertEqual(self.gespeichert(), kern.ORIGINAL)
        self.assertTrue(f.stufen["original"].knopf.get_active())

    def test_renderer_zeile(self):
        f = self.oeffnen()
        self.assertEqual([w for w, _ in f.renderer.eintraege], ["auto", "opengl", "vulkan", "gpu", "software"])
        self.assertEqual(f.renderer.get_selected(), 0)
        self.assertNotIn("--renderer", f.befehl_zeile.get_subtitle())
        f.renderer.set_selected(2)
        self.assertEqual(self.gespeichert().renderer, "vulkan")
        self.assertIn("--renderer vulkan", f.befehl_zeile.get_subtitle())
        f.renderer.set_selected(3)
        self.assertEqual(self.gespeichert().renderer, "gpu")
        self.assertIn("--renderer gpu", f.befehl_zeile.get_subtitle())
        f.renderer.set_selected(0)
        self.assertEqual(self.gespeichert().renderer, "auto")
        self.assertNotIn("--renderer", f.befehl_zeile.get_subtitle())

    def _punkte_pruefen(self, f, hd, breit, wann):
        """Anzeige, Zustand und Rahmen jeder Karte müssen zusammenpassen."""
        for karte, soll in ((f.original, not hd), (f.hd, hd), (f.stufen["original"], not breit), (f.stufen["wqhd"], breit)):
            kreis = karte.knopf.get_first_child()
            ist = (
                karte.knopf.get_active(), karte.has_css_class("gewaehlt"),
                bool(kreis.get_state_flags() & Gtk.StateFlags.CHECKED),
            )
            self.assertEqual(ist, (soll,) * 3, f"{karte.name}, {wann}: aktiv, Rahmen, Punkt")

    def test_auswahlpunkt_nach_wechsel(self):
        f = self.oeffnen()
        self._punkte_pruefen(f, False, False, "beim Öffnen")
        for hd, breit in ((True, True), (False, False), (True, False), (False, True), (False, False)):
            (f.hd if hd else f.original).knopf.set_active(True)
            (f.stufen["wqhd"] if breit else f.stufen["original"]).knopf.set_active(True)
            self._punkte_pruefen(f, hd, breit, f"nach Wechsel {hd} {breit}")
            self.assertEqual((self.gespeichert().hd, self.gespeichert().breitbild), (hd, breit))
        f.hd.knopf.set_active(True)
        f.stufen["wqhd"].knopf.set_active(True)
        f._zuruecksetzen()
        self._punkte_pruefen(f, False, False, "nach Zurücksetzen")

    def test_aufloesungsstufen(self):
        f = self.oeffnen()
        f._monitore_da([])
        self.assertFalse(f.stufenhinweis.get_visible())
        for name in ("1080p", "4k", "wqhd", "original", "4k"):
            f.stufen[name].knopf.set_active(True)
            e = self.gespeichert()
            self.assertEqual((e.breitbild, e.ausgabe), kern.STUFEN[name])
            self.assertEqual([n for n, k in f.stufen.items() if k.has_css_class("gewaehlt")], [name])
            self.assertEqual(f.ausgabe.get_selected(), kern.AUSGABE.index(e.ausgabe))
            self.assertFalse(f.stufenhinweis.get_visible())
        # Abweichende Kombination unter „Erweitert“: keine Stufe gewählt, mit Hinweis.
        f.ausgabe.set_selected(0)
        self.assertEqual([n for n, k in f.stufen.items() if k.knopf.get_active()], [])
        self.assertIn("Breitbild", f.stufenhinweis.get_label())
        self.assertTrue(f.stufenhinweis.get_visible())
        f.stufen["1080p"].knopf.set_active(True)
        self.assertEqual(self.gespeichert().ausgabe, "1920x1080")
        self.assertFalse(f.stufenhinweis.get_visible())
        # 1080p auf einem größeren Monitor: Hinweis auf WQHD, der mit der Stufe wieder verschwindet.
        f._monitore_da([kern.Monitor(0, "Testmonitor", 2560, 1440, True)])
        self.assertTrue(f.stufenhinweis.get_visible())
        self.assertIn("2560 × 1440", f.stufenhinweis.get_label())
        self.foto("hinweis-1080p")
        f.stufen["wqhd"].knopf.set_active(True)
        self.assertFalse(f.stufenhinweis.get_visible())

    def test_monitor_mit_edid_namen(self):
        f = self.oeffnen()
        text = lambda: f.monitor.get_selected_item().get_string()
        self.assertTrue(lauf_schleife(lambda: f.monitore_bekannt))
        f._monitore_da([])
        self.assertEqual(text(), "Größter Monitor")
        acer = kern.Monitor(0, 'Acer 27"', 2560, 1440, True, 'Acer 27"')
        samsung = kern.Monitor(1, "Samsung", 1920, 1080, False, "Samsung")
        geraete = [('Acer 27"', 0, 0, 74994, "Acer VG270U"), ("Samsung", 0, 0, 60000, "SyncMaster")]
        with mock.patch.object(oberflaeche, "geraetedaten", lambda: geraete):
            f._monitore_da([acer, samsung])
            namen = [t for _, t in f.monitor.eintraege]
            self.assertEqual(namen, ["Acer VG270U", "SyncMaster", "Immer der Hauptmonitor"])
            self.assertEqual(f.monitor.get_subtitle(), "Hier erscheint das Spiel, 2560 × 1440 Bildpunkte")
            self.assertEqual(text(), namen[0])
            # Nur das Anzeigen ändert die Vorgabe nicht; gespeichert wird der Name für s3play.
            self.assertEqual(f.e.monitor, "largest")
            for stelle, wert in ((1, "Samsung"), (0, 'Acer 27"'), (2, "primary"), (0, 'Acer 27"')):
                f.monitor.set_selected(stelle)
                lauf_schleife(dauer=0.2)
                self.assertEqual(self.gespeichert().monitor, wert)
                self.assertEqual([t for _, t in f.monitor.eintraege], namen)
                self.assertEqual(text(), namen[stelle])
            f._monitore_da([samsung])
            self.assertIn("nicht angeschlossen", text())
            self.assertEqual(f.monitor.get_subtitle(), "Nicht angeschlossen, das Spiel erscheint auf SyncMaster")

    def test_bildrate_nennt_hertz(self):
        f = self.oeffnen()
        text = lambda: f.bildrate.get_selected_item().get_string()
        self.assertTrue(lauf_schleife(lambda: f.monitore_bekannt))
        f._monitore_da([])
        self.assertEqual(text(), "Wie der Monitor")
        acer, dell = kern.Monitor(0, "Acer", 2560, 1440, False, "Acer"), kern.Monitor(1, "Dell", 1920, 1080, True, "Dell")
        raten = [("Acer", 0, 0, 74994, ""), ("Dell", 0, 0, 143856, "")]
        with mock.patch.object(oberflaeche, "geraetedaten", lambda: raten):
            f._monitore_da([acer, dell])
            self.assertEqual(text(), "Wie der Monitor (75 Hz)")
            f.monitor.set_selected(2)  # Immer der Hauptmonitor
            lauf_schleife(dauer=0.2)
            self.assertEqual(text(), "Wie der Monitor (144 Hz)")
            f.bildrate.set_selected(1)
            self.assertEqual(self.gespeichert().bildrate, "60")
            f.bildrate.set_selected(0)
            self.assertEqual(self.gespeichert().bildrate, "auto")
            # Abgezogen: Es gilt wieder der größte Monitor, auch für die Bildrate.
            f.monitor.set_selected(1)
            self.assertEqual(self.gespeichert().monitor, "Dell")
            f._monitore_da([acer])
            self.assertEqual(text(), "Wie der Monitor (75 Hz)")
            raten.clear()
            f._monitore_da([acer])
            self.assertEqual(text(), "Wie der Monitor")

    def test_hinweise_zu_monitor_und_4k(self):
        kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, hd=True))
        f = self.oeffnen()
        f._monitore_da([kern.Monitor(0, "Testmonitor", 2560, 1440, True)])
        marken = {n: k.marke.get_label() for n, k in f.stufen.items() if k.marke.get_visible()}
        self.assertEqual(marken, {"wqhd": "Passt zu deinem Monitor"})
        self.assertEqual(f.hd.marke.get_label(), "Empfohlen")
        f.stufen["4k"].knopf.set_active(True)
        self.assertIn("nur 2560 × 1440", f.stufenhinweis.get_label())
        # Auf einem 4K-Monitor zählt, welche Detailstufe die Pakete haben.
        f._monitore_da([kern.Monitor(0, "Testmonitor", 3840, 2160, True)])
        self.assertIn("Stufe 3×", f.stufenhinweis.get_label())
        self.assertFalse(f.hd_faktor.get_sensitive())
        for n in kern.HD_DATEIEN:
            (self.hd / f"{n}.s3hd").write_bytes(paket(faktor=3))
        f.pruefen()
        self.assertTrue(lauf_schleife(lambda: not f._prueft))
        self.assertIn("auf 3×", f.stufenhinweis.get_label())
        self.assertIn("passt nicht", f.status.get_label())
        self.assertTrue(f.hd_faktor.get_sensitive())
        f.hd_faktor.set_selected(1)
        self.assertFalse(f.stufenhinweis.get_visible())
        self.assertEqual(f.status.get_label(), "")
        self.assertIn("--hd-factor 3", f.befehl_zeile.get_subtitle())
        # Die Liste schrumpft erst nach dem Signal, sonst stürzt libadwaita ab.
        self.assertEqual(f.hd_faktor.get_model().get_n_items(), 2)
        lauf_schleife(dauer=0.1)
        self.assertEqual(f.hd_faktor.get_model().get_n_items(), 1)
        self.assertEqual(f.hd_faktor.get_selected_item().get_string(), dict(oberflaeche.HD_FAKTOR)["3"])
        self.assertEqual(self.gespeichert().hd_faktor, "3")
        # Ohne HD gilt der 4K-Hinweis nicht.
        f._uebernehmen(kern.replace(f.e, hd_faktor="2"))
        f.original.knopf.set_active(True)
        self.assertFalse(f.stufenhinweis.get_visible())

    def test_karten_je_reihe(self):
        f = self.oeffnen()
        waagerecht, senkrecht = Gtk.Orientation.HORIZONTAL, Gtk.Orientation.VERTICAL
        for breite, reihe, paar in ((760, waagerecht, waagerecht), (600, senkrecht, waagerecht), (400, senkrecht, senkrecht)):
            f.set_default_size(breite, 940)
            lauf_schleife(dauer=0.6)
            self.assertEqual({r.get_orientation() for r in f.reihen}, {reihe}, breite)
            self.assertEqual({p.get_orientation() for p in f.paare}, {paar}, breite)

    def test_aeltere_breitbild_einstellung_bleibt(self):
        self.p.einstellungen.parent.mkdir(parents=True, exist_ok=True)
        self.p.einstellungen.write_text("[launcher]\nbreitbild = ja\n")
        vorher = self.p.einstellungen.read_bytes()
        f = self.oeffnen()
        self.assertTrue(f.stufenhinweis.get_visible())
        self.assertIn("--resolution 1280x720", f.befehl_zeile.get_subtitle())
        self.assertNotIn("--output", f.befehl_zeile.get_subtitle())
        self.assertEqual(self.p.einstellungen.read_bytes(), vorher)

    def test_auswahlpunkt_mit_der_maus(self):
        f = self.oeffnen()
        lauf_schleife(dauer=0.6)
        for ziel, hd, breit in (
            (f.hd, True, False), (f.original, False, False), (f.stufen["wqhd"].knopf, False, True),
            (f.stufen["original"].knopf.get_first_child(), False, False), (f.stufen["original"], False, False),
        ):
            ok, p = ziel.compute_point(f, Graphene.Point().init(ziel.get_width() / 2, ziel.get_height() / 2))
            self.assertTrue(ok)
            klick = subprocess.Popen(
                ["xdotool", "mousemove", str(int(p.x)), str(int(p.y)), "sleep", "0.1", "click", "1"]
            )
            lauf_schleife(dauer=0.5)
            self.assertEqual(klick.wait(), 0)
            self._punkte_pruefen(f, hd, breit, "nach Mausklick")

    def test_auswahlpunkt_kontrast(self):
        """Misst am gezeichneten Bild: Punkt gegen Kreisfläche mindestens 3:1, sonst leerer Kreis."""
        f = self.oeffnen()
        f.hd.knopf.set_active(True)
        f.original.knopf.set_active(True)
        stil = Adw.StyleManager.get_default()
        self.addCleanup(stil.set_color_scheme, Adw.ColorScheme.DEFAULT)
        for name, schema in (("hell", Adw.ColorScheme.FORCE_LIGHT), ("dunkel", Adw.ColorScheme.FORCE_DARK)):
            stil.set_color_scheme(schema)
            lauf_schleife(dauer=0.6)
            if FOTOS:
                self._zeichnen(f"{FOTOS}/punkte-{name}.png")
            for karte, gewaehlt in ((f.original, True), (f.hd, False), (f.stufen["original"], True), (f.stufen["wqhd"], False)):
                datei = self.t / "kreis.png"
                self._zeichnen(datei, karte.knopf.get_first_child())
                bild = GdkPixbuf.Pixbuf.new_from_file(str(datei))
                x, y = bild.get_width() / 2, bild.get_height() / 2
                punkt, rest = _helligkeit(bild, x, y), _helligkeit(bild, x + 6.5, y)
                kontrast = (max(punkt, rest) + 0.05) / (min(punkt, rest) + 0.05)
                if FOTOS:
                    print(f"{name} {karte.name}: {kontrast:.1f}")
                if gewaehlt:
                    self.assertGreaterEqual(kontrast, 3, f"{karte.name}, {name}")
                else:
                    self.assertLess(kontrast, 1.1, f"{karte.name}, {name}")

    def test_sprache_umstellen(self):
        kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, hd=True, maus=True))
        f = self.oeffnen()
        f.ansicht.push_by_tag("erweitert")
        f.sprache.set_selected(2)
        self.assertTrue(lauf_schleife(lambda: f.startknopf.get_child().get_label() == "_Start game"))
        self.assertEqual(self.gespeichert(), kern.replace(kern.ORIGINAL, hd=True, maus=True, sprache="en"))
        self.assertEqual(f.ansicht.get_visible_page().get_tag(), "erweitert")
        fokus = f.get_focus()
        self.assertTrue(fokus is f.sprache or fokus.is_ancestor(f.sprache), "Fokus bleibt auf der Zeile")
        self.assertEqual(f.status.get_label(), "")
        self.assertTrue(f.hd.knopf.get_active() and f.maus.get_active())
        self.assertEqual([t for _, t in f.sprache.eintraege], ["Same as the system", "Deutsch", "English"])
        self.assertIn("S3_LANG=en", f.befehl_zeile.get_subtitle())
        self.assertEqual(f.kopfbild.masse[1], 132)
        f._zuruecksetzen()
        self.assertEqual(self.gespeichert(), kern.replace(kern.ORIGINAL, sprache="en"), "Sprache bleibt")
        f.sprache.set_selected(0)
        self.assertTrue(lauf_schleife(lambda: f.startknopf.get_child().get_label() == "Spiel _starten"))
        f.ansicht.pop()
        self.assertTrue(lauf_schleife(lambda: f.get_default_widget() is f.startknopf), "Eingabe startet das Spiel")
        self.assertEqual(self.gespeichert(), kern.ORIGINAL)

    def test_alt_tasten_eindeutig(self):
        """Auf jeder Seite darf ein Buchstabe nur ein Bedienelement erreichen, in beiden Sprachen."""
        for wahl in ("de", "en"):
            kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, sprache=wahl))
            f = self.oeffnen()
            for tag in ("start", "erweitert"):
                texte = []
                for w in kinder(f.ansicht.find_page(tag)):
                    if isinstance(w, (Gtk.Button, Gtk.Label, Adw.ButtonContent)) and w.get_use_underline():
                        texte.append(w.get_label() or "")
                    elif isinstance(w, Adw.PreferencesRow) and w.get_use_underline():
                        texte.append(w.get_title())
                tasten = {}
                for t in set(filter(lambda t: "_" in t, texte)):
                    tasten.setdefault(t[t.index("_") + 1].lower(), []).append(t)
                self.assertGreaterEqual(len(tasten), 9)
                self.assertEqual({k: t for k, t in tasten.items() if len(t) > 1}, {}, f"{wahl}, {tag}")
            f.destroy()

    def test_experimentelles_steht_unter_erweitert(self):
        f = self.oeffnen()
        start, erweitert = (f.ansicht.find_page(s) for s in ("start", "erweitert"))
        self.assertTrue(f.tag_nacht.is_ancestor(f.experimentell) and f.experimentell.is_ancestor(erweitert))
        self.assertFalse(f.tag_nacht.is_ancestor(start))
        self.assertFalse(f.tag_nacht.get_active(), "aus, bis man es einschaltet")
        self.assertNotIn("unbekannt", f.experimentell.get_description())
        f.tag_nacht.set_active(True)
        self.assertEqual(self.gespeichert(), kern.replace(kern.ORIGINAL, tag_nacht=True))
        self.assertIn("--day-night", f.befehl_zeile.get_subtitle())
        f._zuruecksetzen()
        self.assertFalse(f.tag_nacht.get_active())
        self.assertEqual(self.gespeichert(), kern.ORIGINAL)

    def test_experimentelles_mit_unbekannter_exe(self):
        with mock.patch.object(kern, "exe_bekannt", lambda _o: False):
            f = self.oeffnen()
            self.assertIn("unbekannten S3.EXE", f.experimentell.get_description())

    def test_lieblingsvolk(self):
        f = self.oeffnen()
        self.assertEqual(list(f.volkkarten), list(kern.VOELKER))
        self.assertTrue(f.volkkarten["alle"].knopf.get_active())
        for volk in kern.VOELKER[1:]:
            f.volkkarten[volk].knopf.set_active(True)
            self.assertEqual(self.gespeichert(), kern.replace(kern.ORIGINAL, volk=volk))
            self.assertEqual([v for v, k in f.volkkarten.items() if k.knopf.get_active()], [volk])
        befehl = f.befehl_zeile.get_subtitle()
        f.sprache.set_selected(2)
        self.assertTrue(lauf_schleife(lambda: f.startknopf.get_child().get_label() == "_Start game"))
        self.assertTrue(f.volkkarten[volk].knopf.get_active(), "Sprachwechsel behält das Volk")
        for andere in ("asiaten", "alle"):
            f.volkkarten[andere].knopf.set_active(True)
            self.assertEqual(
                [v for v in kern.VOELKER if f.has_css_class(v)], [andere], "nur die Farbe des gewählten Volks"
            )
        f.sprache.set_selected(0)
        self.assertTrue(lauf_schleife(lambda: f.startknopf.get_child().get_label() == "Spiel _starten"))
        f._zuruecksetzen()
        self.assertTrue(f.volkkarten["alle"].knopf.get_active())
        self.assertEqual(f.befehl_zeile.get_subtitle(), befehl, "das Spiel erfährt nichts vom Volk")

    def test_helle_und_dunkle_ansicht(self):
        stil = Adw.StyleManager.get_default()
        self.addCleanup(stil.set_color_scheme, Adw.ColorScheme.DEFAULT)
        f = self.oeffnen()
        system = stil.get_dark()
        andere = "hell" if system else "dunkel"
        befehl = f.befehl_zeile.get_subtitle()
        self.assertEqual(f.hell_dunkel.get_active(), system)
        f.hell_dunkel.set_active(not system)
        self.assertEqual(stil.get_dark(), not system)
        self.assertEqual(self.gespeichert(), kern.replace(kern.ORIGINAL, ansicht=andere))
        self.assertEqual(f.befehl_zeile.get_subtitle(), befehl, "das Spiel erfährt nichts von der Ansicht")
        f.sprache.set_selected(2)
        self.assertTrue(lauf_schleife(lambda: f.startknopf.get_child().get_label() == "_Start game"))
        self.assertEqual(f.hell_dunkel.get_active(), not system, "Sprachwechsel behält die Ansicht")
        f.sprache.set_selected(0)
        self.assertTrue(lauf_schleife(lambda: f.startknopf.get_child().get_label() == "Spiel _starten"))
        f.hell_dunkel.set_active(system)
        self.assertEqual(stil.get_dark(), system)
        self.assertEqual(self.gespeichert(), kern.ORIGINAL, "folgt wieder dem System")
        f.hell_dunkel.set_active(not system)
        f._zuruecksetzen()
        self.assertEqual(f.hell_dunkel.get_active(), system)
        self.assertEqual(self.gespeichert(), kern.ORIGINAL)

    def test_fokusrahmen_nur_bei_tastaturbedienung(self):
        f = self.oeffnen()
        lauf_schleife(dauer=0.6)

        def bedienen(*befehl):
            lauf = subprocess.Popen(["xdotool", *befehl])
            lauf_schleife(dauer=0.6)
            self.assertEqual(lauf.wait(), 0)

        self.assertFalse(f.has_css_class("tastatur"), "beim Start gibt es nur den Auswahlrahmen")
        fenster = subprocess.run(
            ["xdotool", "search", "--onlyvisible", "--name", "Terra Renovata"], capture_output=True, text=True
        ).stdout.split()[0]
        bedienen("windowfocus", fenster)
        for taste in ("Tab", "Right"):
            bedienen("key", taste)
            self.assertTrue(f.has_css_class("tastatur"), taste)
            f.set_focus_visible(False)
            self.assertTrue(f.has_css_class("tastatur"), "bleibt, auch wenn GTK den Fokus ausblendet")
            ok, p = f.original.compute_point(f, Graphene.Point().init(20, 20))
            self.assertTrue(ok)
            bedienen("mousemove", str(int(p.x)), str(int(p.y)), "click", "1")
            self.assertFalse(f.has_css_class("tastatur"), "nach einem Mausklick")

    def test_gespeicherte_ansicht_gilt_beim_start(self):
        stil = Adw.StyleManager.get_default()
        self.addCleanup(stil.set_color_scheme, Adw.ColorScheme.DEFAULT)
        for ansicht, dunkel in (("dunkel", True), ("hell", False)):
            kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, ansicht=ansicht))
            f = self.oeffnen()
            self.assertEqual((stil.get_dark(), f.hell_dunkel.get_active()), (dunkel, dunkel))

    def test_original_braucht_keine_hd_pakete(self):
        for x in self.hd.iterdir():
            x.unlink()
        f = self.oeffnen()
        self.assertEqual(f.status.get_label(), "")

    def test_ohne_hd_pakete(self):
        for x in self.hd.iterdir():
            x.unlink()
        kern.speichern(self.p.einstellungen, kern.Einstellungen(hd=True))
        f = self.oeffnen()
        self.assertFalse(f.hd.knopf.get_sensitive())
        self.assertTrue(f.original.knopf.get_active())
        self.assertIn("fehlen die HD-Pakete", f.hd.untertitel.get_label())
        self.assertFalse(f.hd.marke.get_visible(), "ohne Pakete keine Empfehlung")
        self.assertEqual(f.status.get_label(), "Bereit, aber ohne HD-Grafik")
        self.assertTrue(f.hd_knopf.get_sensitive(), "der Ordner bleibt wählbar")
        self.assertTrue(f.startknopf.get_sensitive())
        self.assertTrue(self.gespeichert().hd)
        self.foto("hd-gesperrt")
        f.hd_ordner_setzen(self.t)
        self.assertEqual(self.gespeichert().hd_ordner, "")
        anders = self.t / "pakete"
        anders.mkdir()
        (anders / "01.s3hd").write_bytes(paket())
        f.hd_ordner_setzen(anders)
        self.assertTrue(lauf_schleife(lambda: f.hd.knopf.get_active()))
        self.assertIn("unvollständig", f.status.get_label())

    def test_neuer_boden(self):
        self.p.boden.write_bytes(kacheln())
        kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, hd=True))
        f = self.oeffnen()
        self.assertEqual([t for _, t in f.boden.eintraege], ["Weich", "Hart", "Neu gestaltet"])
        f.boden.set_selected(2)
        self.assertEqual(self.gespeichert().hd_boden, "eigen")
        befehl = f.befehl_zeile.get_subtitle()
        self.assertIn("--hd-ground eigen", befehl)
        self.assertIn('S3_HD_BODEN="$HOME/.local/share/s3-native/hd/ground.bin"', befehl)
        self.assertEqual(f.status.get_label(), "")
        ziel = self.t / "ziel"
        self.attrappe(ZIEL=ziel)
        f.starten()
        self.assertTrue(lauf_schleife(lambda: self.app.beendet))
        self.assertIn("eigen", ziel.read_text().splitlines())
        self.assertIn(f"S3_HD_BODEN={self.p.boden}", Path(f"{ziel}.env").read_text().splitlines())

    def test_neuer_boden_fehlt(self):
        kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, hd=True, hd_boden="eigen"))
        f = self.oeffnen()
        self.assertEqual(f.boden.eintraege[2][1], "Neu (fehlt)")
        self.assertIn("es gilt der weiche Boden", f.boden.get_subtitle())
        self.assertIn("HD-Boden fehlt", f.status.get_label())
        self.assertIn("--hd-ground soft", f.befehl_zeile.get_subtitle())
        self.assertTrue(f.startknopf.get_sensitive())
        self.assertEqual(self.gespeichert().hd_boden, "eigen", "die Wahl bleibt gespeichert")
        f.ansicht.push_by_tag("erweitert")
        self.foto("boden-fehlt")
        self.p.boden.write_bytes(kacheln())
        f.pruefen()
        self.assertTrue(lauf_schleife(lambda: not f._prueft))
        self.assertIn("--hd-ground eigen", f.befehl_zeile.get_subtitle())
        self.foto("boden-neu")

    def test_grafikpakete_wechseln(self):
        for name in ("bisher", "neu-gestaltet"):
            (self.hd / name).mkdir()
            for d in self.hd.glob("*.s3hd"):
                shutil.copy(d, self.hd / name)
        for d in self.hd.glob("*.s3hd"):
            d.unlink()
        kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, hd=True))
        f = self.oeffnen()
        self.assertEqual([t for _, t in f.pakete.eintraege], ["Bisher", "Neu gestaltet"])
        for stelle, name in ((1, "neu-gestaltet"), (0, "bisher")):
            f.pakete.set_selected(stelle)
            self.assertNotIn("keine Pakete mehr", f.pakete.get_subtitle())
            self.assertEqual(self.gespeichert().hd_ordner, str(self.hd / name))
            self.assertTrue(lauf_schleife(lambda: not f._prueft))
            self.assertEqual(f.pakete.get_selected(), stelle)
            self.assertIn(f'S3_HD_DIR="$HOME/.local/share/s3-native/hd/{name}"', f.befehl_zeile.get_subtitle())
        fremd = self.t / "fremd"
        shutil.copytree(self.hd / "bisher", fremd)
        f.hd_ordner_setzen(fremd)
        self.assertEqual(f.pakete.eintraege[-1], (str(fremd), "$HOME/fremd"))

    def test_spieldateien_fehlen(self):
        (self.p.spiel / "S3.EXE").unlink()
        f = self.oeffnen()
        self.assertTrue(f.fehlt.get_visible())
        self.assertEqual(f.fehlt.titel.get_label(), "Spieldateien nicht gefunden")
        self.assertFalse(f.startknopf.get_sensitive())
        self.foto("spieldateien-fehlen")
        f.spielordner_setzen(self.t)
        self.assertEqual(self.gespeichert().spielordner, "")
        neu = self.t / "neu"
        neu.mkdir()
        (neu / "S3.EXE").touch()
        f.spielordner_setzen(neu)
        self.assertTrue(lauf_schleife(f.startknopf.get_sensitive))
        self.assertFalse(f.fehlt.get_visible())
        self.assertIn("$HOME/neu", f.befehl_zeile.get_subtitle())

    def test_programm_fehlt(self):
        self.p = kern.replace(self.p, programm=self.t / "s3play")
        f = self.oeffnen()
        self.assertEqual(f.fehlt.titel.get_label(), "Spielprogramm nicht gefunden")
        self.assertFalse(f.startknopf.get_sensitive())
        self.foto("programm-fehlt")

    def test_kaputte_einstellungen(self):
        self.p.einstellungen.parent.mkdir(parents=True)
        self.p.einstellungen.write_bytes(b"\xff\xfekaputt")
        f = self.oeffnen()
        self.assertTrue(f.hinweis.get_visible())
        self.foto("hinweis")
        self.assertTrue(f.original.knopf.get_active())
        f.maus.set_active(True)
        self.assertTrue(self.gespeichert().maus)
        sicherung = self.p.einstellungen.with_name("s3-launcher.conf.defekt")
        self.assertEqual(sicherung.read_bytes(), b"\xff\xfekaputt")

    def test_abgezogener_monitor(self):
        kern.speichern(self.p.einstellungen, kern.Einstellungen(monitor="Fernseher"))
        self.attrappe(ZIEL=self.t / "ziel")
        f = self.oeffnen()
        self.assertIn("nicht angeschlossen", f.monitor.eintraege[-1][1])
        f.ansicht.push_by_tag("erweitert")
        self.foto("monitor-abgezogen")
        f.startknopf.emit("clicked")
        self.assertTrue(lauf_schleife(lambda: self.app.beendet))
        argumente = (self.t / "ziel").read_text().split()
        self.assertEqual(argumente[argumente.index("--display") + 1], "largest")
        self.assertEqual(self.gespeichert().monitor, "Fernseher")

    def test_lizenz_und_repository(self):
        f = self.oeffnen()
        adressen = []
        f._netz_oeffnen = adressen.append
        knoepfe, offen = [], [f.projekt_zeile.get_parent()]
        while offen:
            w = offen.pop(0)
            if isinstance(w, Gtk.Button):
                knoepfe.append(w)
            kind = w.get_first_child()
            while kind:
                offen.append(kind)
                kind = kind.get_next_sibling()
        for knopf in knoepfe:
            knopf.emit("clicked")
        basis = "https://github.com/Kattuul/terra-renovata"
        self.assertEqual(adressen, [f"{basis}/blob/main/LICENSE", f"{basis}/blob/main/docs/LEGAL.md", basis])
        self.assertEqual(f.projekt_zeile.get_subtitle(), basis)

    def test_normales_ende(self):
        self.attrappe(DAUER=1.5)
        f = self.oeffnen()
        f.startknopf.emit("clicked")
        f.starten()
        self.assertFalse(f.startknopf.get_sensitive())
        self.assertTrue(lauf_schleife(lambda: not f.get_visible(), 1.4), "Fenster blendet sich aus")
        self.app.activate()
        self.assertTrue(f.get_visible())
        self.assertEqual(f.status.get_label(), "Das Spiel läuft")
        self.assertFalse(f.startknopf.get_sensitive())
        self.assertTrue(lauf_schleife(lambda: self.app.beendet))
        self.assertFalse(f.absturz.get_visible())
        self.assertEqual(self.p.protokoll.read_text().count(kern.STARTMARKE), 1)

    def test_absturz_mit_hd(self):
        kern.speichern(self.p.einstellungen, kern.Einstellungen(hd=True))
        self.attrappe(DAUER=1, SIGNAL="SEGV", ZIEL=self.t / "ziel")
        f = self.oeffnen()
        f.startknopf.emit("clicked")
        self.assertTrue(lauf_schleife(lambda: not f.get_visible()))
        self.assertTrue(lauf_schleife(f.absturz.get_visible))
        self.assertTrue(f.get_visible())
        self.assertFalse(self.app.beendet)
        self.assertEqual(f.absturz.titel.get_label(), "Das Spiel wurde unerwartet beendet")
        knoepfe = [k for k in kinder(f.absturz) if isinstance(k, Gtk.Button)]
        self.assertEqual([k.get_label() for k in knoepfe], ["Mit Original_grafik starten", "Pro_tokoll öffnen"])
        self.assertIn("--hd", (self.t / "ziel").read_text().split())
        lauf_schleife(f.startknopf.get_sensitive)
        self.foto("absturz")
        self.attrappe(SIGNAL="", DAUER=0)
        knoepfe[0].emit("clicked")
        self.assertTrue(lauf_schleife(lambda: self.app.beendet))
        self.assertNotIn("--hd", (self.t / "ziel").read_text().split())
        self.assertTrue(self.gespeichert().hd)

    def test_absturz_ohne_hd_und_code_null(self):
        self.attrappe(MELDUNG="the game stopped: x")
        f = self.oeffnen()
        f.startknopf.emit("clicked")
        self.assertTrue(lauf_schleife(f.absturz.get_visible))
        self.assertEqual(len([k for k in kinder(f.absturz) if isinstance(k, Gtk.Button)]), 1)

    def test_fremdes_spiel_sperrt_den_start(self):
        fd = kern._sperren(self.p.sperre)
        f = self.oeffnen()
        self.assertEqual(f.status.get_label(), "Das Spiel läuft bereits")
        self.assertFalse(f.startknopf.get_sensitive())
        os.close(fd)
        self.assertTrue(lauf_schleife(f.startknopf.get_sensitive))

    def test_fotos(self):
        self._fotos("de", "")

    def test_fotos_englisch(self):
        self._fotos("en", "en-")

    def _fotos(self, wahl, vorsilbe):
        if not FOTOS:
            self.skipTest("ohne FOTOS")
        kern.speichern(self.p.einstellungen, kern.replace(kern.ORIGINAL, sprache=wahl))
        stil = Adw.StyleManager.get_default()
        f = self.oeffnen()
        self.addCleanup(stil.set_color_scheme, Adw.ColorScheme.DEFAULT)
        einstellungen = Gtk.Settings.get_default()
        dpi = einstellungen.get_property("gtk-xft-dpi")
        self.addCleanup(einstellungen.set_property, "gtk-xft-dpi", dpi)

        def rollen(seite, ende):
            for w in kinder(f):
                if isinstance(w, Gtk.ScrolledWindow) and w.get_mapped():
                    a = w.get_vadjustment()
                    a.set_value(a.get_upper() if ende else 0)

        for groesse in (1, 2):
            einstellungen.set_property("gtk-xft-dpi", 96 * 1024 * groesse)
            for name, schema in (("hell", Adw.ColorScheme.FORCE_LIGHT), ("dunkel", Adw.ColorScheme.FORCE_DARK)):
                stil.set_color_scheme(schema)
                f.hd.knopf.set_active(name == "dunkel")
                for seite in ("start", "erweitert"):
                    if seite == "erweitert":
                        f.ansicht.push_by_tag(seite)
                    lauf_schleife(dauer=0.6)
                    rollen(seite, False)
                    self.foto(f"{vorsilbe}{seite}-{name}-text{groesse}")
                    rollen(seite, True)
                    self.foto(f"{vorsilbe}{seite}-{name}-text{groesse}-unten")
                    rollen(seite, False)
                f.ansicht.pop()
                lauf_schleife(dauer=0.6)
        for name, b, h, groesse in (("schmal", 380, 800, 1), ("schmal-text2", 480, 800, 2),
                                    ("niedrig", 760, 480, 1), ("breit", 1700, 920, 1)):
            einstellungen.set_property("gtk-xft-dpi", 96 * 1024 * groesse)
            f.set_default_size(b, h)
            self.foto(f"{vorsilbe}start-{name}")


if __name__ == "__main__":
    unittest.main()
