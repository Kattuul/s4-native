"""Oberfläche des Launchers mit GTK4 und libadwaita."""

from __future__ import annotations

import os
import subprocess
import threading
import time
from dataclasses import replace
from pathlib import Path

import gi

gi.require_version("Gtk", "4.0")
gi.require_version("Adw", "1")
from gi.repository import Adw, Gdk, GdkPixbuf, Gio, GLib, Graphene, Gsk, Gtk, Pango

import kern
from sprache import aktuell, einstellen, merken, tr

HIER = Path(__file__).resolve().parent
KENNUNG = "io.github.kattuul.S3Launcher"
NAME = "Terra Renovata"
BAUBEFEHL = "cargo build --release -p s3-play"

FILTER = (("none", merken("Aus")), ("scale2x", merken("Scale2x")), ("hq2x", merken("HQ2x")))
SKALIERUNG = (
    ("pixelart", merken("Pixelgrafik")),
    ("linear", merken("Weich")),
    ("nearest", merken("Hart")),
    ("integer", merken("Ganzzahlig")),
)
BODEN = (("soft", merken("Weich")), ("hard", merken("Hart")), ("eigen", merken("Neu gestaltet")))
BODEN_FEHLT = (*BODEN[:2], ("eigen", merken("Neu (fehlt)")))
BILDRATE = (("auto", merken("Wie der Monitor")), ("60", merken("60 Hz wie bisher")))
RENDERER = (
    ("auto", merken("Wie bisher")),
    ("opengl", merken("OpenGL")),
    ("vulkan", merken("Vulkan")),
    ("gpu", merken("SDL-GPU")),
    ("software", merken("Software")),
)
AUSGABE = (
    ("auto", merken("Wie bisher")), ("1920x1080", merken("1080p (1920 × 1080)")),
    ("2560x1440", merken("WQHD (2560 × 1440)")), ("3840x2160", merken("4K (3840 × 2160)")),
)
HD_FAKTOR = (("2", merken("2× (Vorgabe)")), ("3", merken("3× (für 4K)")))
MONITORE = (("largest", merken("Größter Monitor")), ("primary", merken("Hauptmonitor")))
# Die Namen der Sprachen bleiben unübersetzt, damit jeder seine findet.
SPRACHE = (("auto", merken("Wie das System")), ("de", merken("Deutsch")), ("en", merken("English")))


def uebersetzt(eintraege) -> list[tuple[str, str]]:
    return [(wert, tr(beschriftung)) for wert, beschriftung in eintraege]


def benennen(widget: Gtk.Widget, name: str, beschreibung: str = "") -> None:
    widget.update_property([Gtk.AccessibleProperty.LABEL], [name])
    if beschreibung:
        widget.update_property([Gtk.AccessibleProperty.DESCRIPTION], [beschreibung])


def untertitel_ansagen(zeile: Adw.ActionRow) -> None:
    """Gibt den Untertitel einer Zeile auch als zugängliche Beschreibung aus.

    libadwaita verknüpft Zeile und Untertitel selbst, gelesen wird davon nichts.
    """
    def setzen(*_):
        zeile.reset_relation(Gtk.AccessibleRelation.DESCRIBED_BY)
        zeile.update_property([Gtk.AccessibleProperty.DESCRIPTION], [zeile.get_subtitle() or ""])
    zeile.connect("notify::subtitle", setzen)
    setzen()


def text(inhalt: str = "", *klassen: str, **eigenschaften) -> Gtk.Label:
    label = Gtk.Label(
        label=inhalt, xalign=0, wrap=True, wrap_mode=Pango.WrapMode.WORD_CHAR, **eigenschaften
    )
    for klasse in klassen:
        label.add_css_class(klasse)
    return label


class Bild(Gtk.Widget):
    """Dekoratives SVG, füllt seine Fläche ohne Verzerrung."""

    __gtype_name__ = "S3Bild"

    def __init__(self, breite: int, hoehe: int, **eigenschaften):
        super().__init__(
            accessible_role=Gtk.AccessibleRole.PRESENTATION,
            overflow=Gtk.Overflow.HIDDEN,
            **eigenschaften,
        )
        self.masse = (breite, hoehe)
        self.textur: Gdk.Texture | None = None

    def laden(self, name: str, pixelbreite: int) -> None:
        try:
            puffer = GdkPixbuf.Pixbuf.new_from_file_at_scale(
                str(HIER / "bilder" / name), pixelbreite, -1, True
            )
            self.textur = Gdk.Texture.new_for_pixbuf(puffer)
        except GLib.Error:
            self.textur = None
        self.queue_draw()

    def groesse(self, breite: int, hoehe: int) -> None:
        self.masse = (breite, hoehe)
        self.queue_resize()

    def do_measure(self, richtung, _fuer):
        mass = self.masse[0 if richtung == Gtk.Orientation.HORIZONTAL else 1]
        return mass, mass, -1, -1

    def rahmen(self, b: float, h: float) -> tuple[float, float, float, float]:
        tb, th = self.textur.get_width(), self.textur.get_height()
        faktor = max(b / tb, h / th)
        return (b - tb * faktor) / 2, (h - th * faktor) / 2, tb * faktor, th * faktor

    def do_snapshot(self, snapshot):
        if self.textur is None or not self.get_width():
            return
        flaeche = Graphene.Rect().init(*self.rahmen(self.get_width(), self.get_height()))
        snapshot.append_scaled_texture(self.textur, Gsk.ScalingFilter.TRILINEAR, flaeche)


class Kopfbild(Bild):
    """Bleibt in Originalgröße: schmal links bündig, breit mittig."""

    __gtype_name__ = "S3Kopfbild"
    LINKS, ENTWURF, BREITE = 900, 760, 2560

    def rahmen(self, b, h):
        rand = max(0, (b - self.ENTWURF) / 2)
        faktor = max(1, b / self.BREITE)
        x = rand - self.LINKS if faktor == 1 else 0
        y = -14 if h < 150 else 0
        return x, y, self.BREITE * faktor, 150 * faktor


class Karte(Gtk.Box):
    """Auswahlkarte: Radioknopf mit Titel, Untertitel und Bild."""

    __gtype_name__ = "S3Karte"

    def __init__(self, titel: str, untertitel: str, bild: str | None, gruppe: "Karte | None"):
        super().__init__(orientation=Gtk.Orientation.VERTICAL, overflow=Gtk.Overflow.HIDDEN, hexpand=True)
        self.add_css_class("card")
        self.add_css_class("karte")
        self.name = titel.replace("_", "")
        self.bild = None
        if bild:
            self.bild = Bild(160, 213)
            self.bild.laden(bild, 1120)
            self.append(self.bild)
        inhalt = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, hexpand=True, valign=Gtk.Align.CENTER, spacing=2,
            margin_top=10, margin_bottom=12, margin_start=12, margin_end=12,
        )
        self.knopf = Gtk.CheckButton()
        beschriftung = text(titel, use_underline=True, margin_start=6)
        beschriftung.set_mnemonic_widget(self.knopf)
        self.knopf.set_child(beschriftung)
        if gruppe:
            self.knopf.set_group(gruppe.knopf)
        self.untertitel = text("", "untertitel", margin_start=4)
        inhalt.append(self.knopf)
        inhalt.append(self.untertitel)
        self.append(inhalt)
        self.beschreiben(untertitel)
        self.knopf.connect("toggled", self._gewaehlt)
        klick = Gtk.GestureClick()
        klick.connect("released", self._geklickt)
        self.add_controller(klick)

    def beschreiben(self, untertitel: str) -> None:
        self.untertitel.set_label(untertitel)
        benennen(self.knopf, self.name, untertitel)

    def ausrichten(self, schmal: bool) -> None:
        if self.bild:
            self.set_orientation(
                Gtk.Orientation.HORIZONTAL if schmal else Gtk.Orientation.VERTICAL
            )
            self.bild.groesse(*((144, 96) if schmal else (160, 213)))

    def _gewaehlt(self, knopf):
        if knopf.get_active():
            self.add_css_class("gewaehlt")
        else:
            self.remove_css_class("gewaehlt")

    def _geklickt(self, *_):
        if self.knopf.is_sensitive():
            self.knopf.grab_focus()
            self.knopf.set_active(True)


class Meldung(Gtk.Box):
    """Banner mit Titel, Text und Knöpfen; wird beim Erscheinen angesagt."""

    __gtype_name__ = "S3Meldung"

    def __init__(self, art: str, symbol: str):
        super().__init__(
            orientation=Gtk.Orientation.HORIZONTAL, spacing=14, visible=False,
            accessible_role=Gtk.AccessibleRole.ALERT if art == "alarm" else Gtk.AccessibleRole.STATUS,
        )
        self.dringend = art == "alarm"
        self.add_css_class("meldung")
        self.add_css_class(art)
        self.append(Gtk.Image(
            icon_name=symbol, pixel_size=24, valign=Gtk.Align.START,
            accessible_role=Gtk.AccessibleRole.PRESENTATION,
        ))
        spalte = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6, hexpand=True)
        self.titel = text("", "heading")
        self.text = text("")
        self.knoepfe = Adw.WrapBox(child_spacing=8, line_spacing=8, margin_top=4)
        for kind in (self.titel, self.text, self.knoepfe):
            spalte.append(kind)
        self.append(spalte)

    def zeigen(self, titel: str, inhalt: str, knoepfe) -> None:
        """knoepfe: Paare aus Beschriftung und Aufruf."""
        neu = not self.get_visible() or self.titel.get_label() != titel
        if not neu and self.text.get_label() == inhalt:
            return
        self.titel.set_label(titel)
        self.text.set_label(inhalt)
        while kind := self.knoepfe.get_first_child():
            self.knoepfe.remove(kind)
        for beschriftung, aufruf in knoepfe:
            knopf = Gtk.Button(label=beschriftung, use_underline=True)
            knopf.connect("clicked", lambda _k, a=aufruf: a())
            self.knoepfe.append(knopf)
        benennen(self, titel, inhalt)
        self.set_visible(True)
        dringlichkeit = Gtk.AccessibleAnnouncementPriority
        self.announce(
            f"{titel}. {inhalt}", dringlichkeit.HIGH if self.dringend else dringlichkeit.MEDIUM
        )

    def schliessen(self) -> None:
        self.set_visible(False)


class Auswahlzeile(Adw.ComboRow):
    """ComboRow über Paare aus gespeichertem Wert und Beschriftung."""

    __gtype_name__ = "S3Auswahlzeile"

    def __init__(self, titel: str, untertitel: str, eintraege, geaendert):
        super().__init__(title=titel, subtitle=untertitel, use_underline=True)
        self.eintraege = ()
        self._still = False
        self._geaendert = geaendert
        untertitel_ansagen(self)
        self.setzen(eintraege, eintraege[0][0])
        self.connect("notify::selected", self._gewaehlt)

    def setzen(self, eintraege, wert: str) -> None:
        self._still = True
        if tuple(eintraege) != self.eintraege:
            self.eintraege = tuple(eintraege)
            self.set_model(Gtk.StringList.new([t for _, t in self.eintraege]))
        werte = [w for w, _ in self.eintraege]
        self.set_selected(werte.index(wert))
        self._still = False

    def _gewaehlt(self, *_):
        stelle = self.get_selected()
        if not self._still and stelle < len(self.eintraege):
            self._geaendert(self.eintraege[stelle][0])


class Fenster(Adw.ApplicationWindow):
    __gtype_name__ = "S3LauncherFenster"

    def __init__(self, app: Adw.Application, pfade: kern.Pfade):
        super().__init__(application=app, title=NAME, default_width=760, default_height=920)
        self.app, self.p = app, pfade
        einstellen(kern.laden(pfade.einstellungen)[0].sprache)
        # Noch einmal, jetzt mit Hinweisen in der gewählten Sprache.
        self.e, self.hinweise = kern.laden(pfade.einstellungen)
        self._defekt_sichern = bool(self.hinweise)
        self.lage: kern.Lage | None = None
        self.monitore: list[kern.Monitor] = []
        self.monitore_bekannt = False
        self.lauf: kern.Lauf | None = None
        self.startet = False
        self.laeuft_fremd = False
        self._still = False
        self._prueft = self._nochmal = False
        self._zuletzt_monitore = 0.0
        self._startsperre = threading.Lock()

        self.toasts = Adw.ToastOverlay()
        self.set_content(self.toasts)
        self._aufbauen()

        self.stil = Adw.StyleManager.get_default()
        self.stil.connect("notify::dark", self._farben)
        self.stil.connect("notify::high-contrast", self._farben)
        self.get_settings().connect("notify::gtk-xft-dpi", self._textgroesse)
        self._farben()
        self._umbrueche()
        self._textgroesse()
        self.connect("notify::is-active", self._aktiviert)
        self.connect("close-request", self._schliessen)

        self._zeigen()
        if self.hinweise:
            self.hinweis.zeigen(
                tr("Einstellungen geprüft"),
                "\n".join(self.hinweise),
                [(tr("Ver_standen"), self.hinweis.schliessen)],
            )
        self.pruefen(monitore=True)
        (self.hd if self.e.hd else self.original).knopf.grab_focus()

    # --- Aufbau ----------------------------------------------------------

    def _aufbauen(self) -> None:
        """Baut beide Seiten in der eingestellten Sprache."""
        self.ansicht = Adw.NavigationView()
        self.ansicht.add(self._startseite())
        self.ansicht.add(self._erweitert())
        self.toasts.set_child(self.ansicht)
        self.set_default_widget(self.startknopf)
        # GTK vergisst den Standardknopf, sobald die Startseite verdeckt ist.
        self.ansicht.find_page("start").connect(
            "shown", lambda _s: self.set_default_widget(self.startknopf)
        )

    def _sprache_waehlen(self, wahl: str) -> None:
        if self._still:
            return
        self._uebernehmen(replace(self.e, sprache=wahl))
        vorher = aktuell()
        if einstellen(wahl) != vorher:
            # Erst nach dem Signal, das von einer Zeile der alten Seite kommt.
            GLib.idle_add(self._neu_aufbauen)

    def _neu_aufbauen(self) -> bool:
        self._aufbauen()
        self._farben()
        self._anordnen()
        self._textgroesse()
        self._zeigen()
        self.ansicht.replace_with_tags(["start", "erweitert"])
        self.sprache.grab_focus()
        return GLib.SOURCE_REMOVE

    def _startseite(self) -> Adw.NavigationPage:
        self.kopfbild = Kopfbild(0, 150)
        self.kopftitel = Gtk.Label(
            label=NAME, xalign=0, ellipsize=Pango.EllipsizeMode.END,
            accessible_role=Gtk.AccessibleRole.HEADING,
        )
        self.kopftitel.add_css_class("kopftitel")
        self.kopfzusatz = Gtk.Label(
            label=tr("– für Die Siedler III"), xalign=0, ellipsize=Pango.EllipsizeMode.END,
        )
        self.kopfzusatz.add_css_class("kopfzusatz")
        self.kopftext = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, valign=Gtk.Align.CENTER,
            margin_start=24, margin_end=24, margin_bottom=24,
        )
        self.kopftext.add_css_class("kopftext")
        self.kopftext.append(self.kopftitel)
        self.kopftext.append(self.kopfzusatz)
        self.kopf = Gtk.Overlay(child=self.kopfbild)
        self.kopf.add_css_class("kopf")
        self.kopf.add_overlay(Adw.Clamp(
            child=self.kopftext, maximum_size=760, tightening_threshold=760, can_target=False
        ))
        self.kopf.add_overlay(Adw.HeaderBar(show_title=False, valign=Gtk.Align.START))

        self.absturz = Meldung("alarm", "dialog-warning-symbolic")
        self.fehlt = Meldung("alarm", "dialog-warning-symbolic")
        self.hinweis = Meldung("hinweis", "dialog-information-symbolic")

        self.original = Karte(tr("_Original"), tr("Unveränderte Spielgrafik"), "original.svg", None)
        self.hd = Karte(tr("_HD"), tr("Doppelte Auflösung"), "hd.svg", self.original)
        erste = Karte(tr("Original _4:3"), tr("Auflösung des Originals, bis 1024 × 768"), None, None)
        self.stufen = {
            "original": erste,
            "1080p": Karte(tr("_1080p"), tr("Breitbild, 1920 × 1080"), None, erste),
            "wqhd": Karte(tr("_WQHD"), tr("Breitbild, 2560 × 1440"), None, erste),
            "4k": Karte(tr("4K (_UHD)"), tr("Breitbild, 3840 × 2160"), None, erste),
        }
        self.stufenhinweis = text("", "untertitel")
        self._karte_verbinden(self.original, hd=False)
        self._karte_verbinden(self.hd, hd=True)
        for name, (breitbild, ausgabe) in kern.STUFEN.items():
            self._karte_verbinden(self.stufen[name], breitbild=breitbild, ausgabe=ausgabe)

        self.maus = self._schalter(
            tr("_Karte mit der Maus bewegen"), tr("Rad scrollt, mittlere Taste zieht"), "maus"
        )
        self.namen = self._schalter(
            tr("Spielstände be_nennen"), tr("Fragt vor dem Überschreiben nach"), "spielstaende"
        )
        self.tag_nacht = self._schalter(
            tr("_Tag und Nacht (experimentell)"), tr("Nachts wird die Karte dunkler und bläulich"), "tag_nacht"
        )
        self.komfort = Adw.PreferencesGroup(title=tr("Komfort"))
        self.komfort.add(self.maus)
        self.komfort.add(self.namen)
        self.komfort.add(self.tag_nacht)

        inhalt = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, spacing=20,
            margin_top=20, margin_bottom=20, margin_start=24, margin_end=24,
        )
        self.paare: list[Gtk.Box] = []
        aufloesung = self._kartengruppe(tr("Auflösung"), *self.stufen.values())
        aufloesung.append(self.stufenhinweis)
        for kind in (
            self.absturz, self.fehlt, self.hinweis,
            self._kartengruppe(tr("Grafik"), self.original, self.hd),
            aufloesung,
            self.komfort,
        ):
            inhalt.append(kind)
        self.rollbereich = Gtk.ScrolledWindow(
            hscrollbar_policy=Gtk.PolicyType.NEVER, vexpand=True,
            child=Adw.Clamp(child=inhalt, maximum_size=760, tightening_threshold=760),
        )

        erweitert = Gtk.Button(label=tr("_Erweitert"), use_underline=True, valign=Gtk.Align.CENTER)
        erweitert.connect("clicked", lambda _k: self.ansicht.push_by_tag("erweitert"))
        self.status = Gtk.Label(
            hexpand=True, wrap=True, wrap_mode=Pango.WrapMode.WORD_CHAR,
            justify=Gtk.Justification.CENTER, accessible_role=Gtk.AccessibleRole.STATUS,
        )
        self.startknopf = Gtk.Button(label=tr("Spiel _starten"), use_underline=True, valign=Gtk.Align.CENTER)
        self.startknopf.add_css_class("suggested-action")
        self.startknopf.connect("clicked", lambda _k: self.starten())
        self.fusszeile = Gtk.Box(spacing=12)
        self.fusszeile.append(erweitert)
        self.fusszeile.append(self.status)
        self.fusszeile.append(self.startknopf)
        self.erweitertknopf = erweitert
        self.fuss = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        self.fuss.add_css_class("fuss")
        self.fuss.append(self.fusszeile)

        seite = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        for kind in (self.kopf, self.rollbereich, self.fuss):
            seite.append(kind)
        return Adw.NavigationPage(title=NAME, tag="start", child=seite)

    def _kartengruppe(self, titel: str, *karten: Karte) -> Gtk.Box:
        gruppe = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, spacing=8,
            accessible_role=Gtk.AccessibleRole.RADIO_GROUP,
        )
        benennen(gruppe, titel)
        ueberschrift = text(titel, "heading", accessible_role=Gtk.AccessibleRole.HEADING)
        gruppe.append(ueberschrift)
        reihen = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        for i in range(0, len(karten), 2):
            paar = Gtk.Box(spacing=12, homogeneous=True)
            paar.karten = karten[i:i + 2]
            for karte in paar.karten:
                paar.append(karte)
            self.paare.append(paar)
            reihen.append(paar)
        gruppe.append(reihen)
        return gruppe

    def _schalter(self, titel: str, untertitel: str, feld: str) -> Adw.SwitchRow:
        zeile = Adw.SwitchRow(title=titel, subtitle=untertitel, use_underline=True)
        untertitel_ansagen(zeile)
        zeile.connect("notify::active", lambda z, _p: self._umgestellt(**{feld: z.get_active()}))
        return zeile

    def _erweitert(self) -> Adw.NavigationPage:
        def auswahl(titel, untertitel, eintraege, feld):
            return Auswahlzeile(
                titel, untertitel, uebersetzt(eintraege), lambda wert: self._umgestellt(**{feld: wert})
            )

        def knopfzeile(titel, untertitel, beschriftung, aufruf, name):
            zeile = Adw.ActionRow(title=titel, subtitle=untertitel, use_markup=False)
            knopf = Gtk.Button(label=beschriftung, use_underline=True, valign=Gtk.Align.CENTER)
            knopf.connect("clicked", lambda _k: aufruf())
            untertitel_ansagen(zeile)
            zeile.add_suffix(knopf)
            zeile.set_activatable_widget(knopf)
            # Die Zeile würde den Knopf sonst nur mit ihrem Titel benennen.
            knopf.reset_relation(Gtk.AccessibleRelation.LABELLED_BY)
            knopf.reset_relation(Gtk.AccessibleRelation.DESCRIBED_BY)
            benennen(knopf, name)
            zeile.knopf = knopf
            return zeile

        self.monitor = auswahl(tr("_Monitor"), "", MONITORE, "monitor")
        self.vollbild = self._schalter(
            tr("_Vollbild"), tr("Im Spiel jederzeit mit Alt+Eingabe umschaltbar"), "vollbild"
        )
        self.bildrate = auswahl(tr("_Bildrate"), tr("So oft wird das Bild neu gezeichnet"), BILDRATE, "bildrate")
        self.ausgabe = auswahl(
            tr("_Ausgabegröße"), tr("Fenster-/Vollbildgröße; die Auflösungsstufen stellen sie mit ein"),
            AUSGABE, "ausgabe",
        )
        self.renderer = auswahl(
            tr("R_enderer"), tr("Welches SDL-Backend das Bild auf den Monitor bringt"), RENDERER, "renderer"
        )
        self.filter = auswahl(tr("_Kantenfilter"), tr("Glättet die Kanten der Originalgrafik"), FILTER, "filter")
        self.skalierung = auswahl(
            tr("_Skalierung"), tr("So wird das Bild auf Monitorgröße gebracht"), SKALIERUNG, "skalierung"
        )
        self.boden = auswahl(tr("HD-B_oden"), "", BODEN, "hd_boden")
        self.hd_faktor = auswahl(
            tr("HD-Fak_tor"), tr("Um wie viel HD das Bild zusammensetzt; 3× für native 4K-Details"),
            HD_FAKTOR, "hd_faktor",
        )
        self.pakete = Auswahlzeile(
            tr("_Grafikpakete"), tr("Aussehen von Bäumen, Waren, Tieren und Gebäuden mit HD"),
            (("", tr("Keine gefunden")),), lambda wert: self.hd_ordner_setzen(Path(wert)),
        )
        self.hd_zeile = knopfzeile(
            tr("HD-Pakete"), "", tr("Ordner _wählen"), self._hd_waehlen, tr("Ordner mit HD-Paketen wählen")
        )
        self.befehl_zeile = knopfzeile(
            tr("Startbefehl"), "", tr("Ko_pieren"), self._befehl_kopieren, tr("Startbefehl kopieren")
        )
        self.spiel_zeile = knopfzeile(
            tr("Spieldateien"), "", tr("Ordner wä_hlen"), self._spiel_waehlen, tr("Spielordner wählen")
        )
        self.protokoll_zeile = knopfzeile(
            tr("Protokoll"), kern.anzeige(self.p.protokoll), tr("Ö_ffnen"), self._protokoll_oeffnen,
            tr("Protokoll öffnen"),
        )
        zurueck = knopfzeile(
            tr("Alles auf Original zurücksetzen"), tr("Spielstände bleiben erhalten"), tr("_Zurücksetzen"),
            self._zuruecksetzen, tr("Alles auf Original zurücksetzen"),
        )

        # Nennt beide Sprachen, damit die Zeile auch in der falschen zu finden ist.
        self.sprache = Auswahlzeile(
            tr("Sp_rache (Language)"), tr("Für den Launcher und die Meldungen des Spielprogramms"),
            uebersetzt(SPRACHE), self._sprache_waehlen,
        )

        seite = Adw.PreferencesPage()
        self.grafik_gruppe = Adw.PreferencesGroup(title=tr("Grafik"))
        for gruppe, zeilen in (
            (Adw.PreferencesGroup(title=tr("Bildschirm")), (self.monitor, self.vollbild, self.bildrate, self.ausgabe, self.renderer)),
            (self.grafik_gruppe, (
                self.filter, self.skalierung, self.boden, self.hd_faktor, self.pakete, self.hd_zeile,
            )),
            (Adw.PreferencesGroup(title=tr("Sprache")), (self.sprache,)),
            (
                Adw.PreferencesGroup(title=tr("Hilfe bei Problemen")),
                (self.befehl_zeile, self.protokoll_zeile, self.spiel_zeile, zurueck),
            ),
        ):
            for zeile in zeilen:
                gruppe.add(zeile)
            seite.add(gruppe)
        rahmen = Adw.ToolbarView(content=seite)
        rahmen.add_top_bar(Adw.HeaderBar())
        return Adw.NavigationPage(title=tr("Erweitert"), tag="erweitert", child=rahmen)

    # --- Darstellung -----------------------------------------------------

    def _farben(self, *_):
        dunkel = self.stil.get_dark()
        self.kopfbild.laden("kopf-dunkel.svg" if dunkel else "kopf-hell.svg", 2 * Kopfbild.BREITE)
        self.kopf.set_css_classes(["kopf", "dunkel" if dunkel else "hell"])
        (self.add_css_class if self.stil.get_high_contrast() else self.remove_css_class)("kontrast")

    def _umbrueche(self):
        # Es gilt immer nur ein Umbruch, der zuletzt passende.
        self.umbruch = {}
        for bedingung, lage in (
            ("max-height: 640px", (False, True)),
            ("max-width: 560sp", (True, False)),
            ("max-width: 560sp and max-height: 640px", (True, True)),
        ):
            b = Adw.Breakpoint.new(Adw.BreakpointCondition.parse(bedingung))
            self.umbruch[b] = lage
            self.add_breakpoint(b)
        self.connect("notify::current-breakpoint", self._anordnen)

    def _anordnen(self, *_):
        schmal, niedrig = self.umbruch.get(self.get_current_breakpoint(), (False, False))
        for paar in self.paare:
            paar.set_orientation(
                Gtk.Orientation.VERTICAL if schmal else Gtk.Orientation.HORIZONTAL
            )
            for karte in paar.karten:
                karte.ausrichten(schmal)
        self.kopfbild.groesse(0, 96 if niedrig else 150)
        self.kopftext.set_margin_top(14 if niedrig else 0)
        # Hebt den Zusatz über den dunkleren Hügel im Kopfbild.
        self.kopftext.set_margin_bottom(0 if niedrig else 24)
        (self.kopftext.add_css_class if schmal else self.kopftext.remove_css_class)("schmal")
        self.kopfzusatz.set_visible(not niedrig)
        if schmal and self.status.get_parent() is self.fusszeile:
            self.fusszeile.remove(self.status)
            self.fuss.prepend(self.status)
            self.erweitertknopf.set_hexpand(True)
            self.erweitertknopf.set_halign(Gtk.Align.START)
        elif not schmal and self.status.get_parent() is self.fuss:
            self.fuss.remove(self.status)
            self.fusszeile.insert_child_after(self.status, self.erweitertknopf)
            self.erweitertknopf.set_hexpand(False)

    def _textgroesse(self, *_):
        dpi = self.get_settings().get_property("gtk-xft-dpi")
        faktor = dpi / 1024 / 96 if dpi > 0 else 1
        self.set_size_request(max(360, round(240 * faktor)), 320)
        (self.kopftext.add_css_class if faktor > 1.4 else self.kopftext.remove_css_class)("gross")

    def _wirksam(self) -> kern.Einstellungen:
        return kern.wirksam(self.e, self._hd_moeglich(), self.monitore, self._boden_da())

    def _hd_moeglich(self) -> bool:
        # Vor der ersten Prüfung gilt die gespeicherte Wahl.
        return self.lage is None or self.lage.hd is not None

    def _boden_da(self) -> bool:
        return self.lage is None or self.lage.boden is not None

    def _paketliste(self) -> list[tuple[str, str]]:
        """Gefundene Ordner mit Paketen, benannt nach dem Unterordner, sonst mit ihrem Pfad."""
        if self.lage is None or self.lage.hd is None:
            return [("", tr("Keine gefunden"))]
        ordner = self.lage.hd_auswahl
        if self.lage.hd.ordner not in ordner:
            ordner = (*ordner, self.lage.hd.ordner)
        namen = [
            tr("Standardordner") if o in self.p.hd_orte
            else o.name.replace("-", " ") if o.parent in self.p.hd_orte else ""
            for o in ordner
        ]
        return [
            (str(o), n[:1].upper() + n[1:] if n and namen.count(n) == 1 else kern.anzeige(o))
            for o, n in zip(ordner, namen)
        ]

    def _zeigen(self) -> None:
        """Bringt alle Bedienelemente auf den Stand von Einstellungen und Lage."""
        self._still = True
        e, w, lage = self.e, self._wirksam(), self.lage
        (self.hd if w.hd else self.original).knopf.set_active(True)
        stufe = kern.stufe(e)
        if stufe:
            self.stufen[stufe].knopf.set_active(True)
        else:
            for karte in self.stufen.values():
                karte.knopf.set_active(False)
        gross = kern.zu_klein(w, self.monitore)
        self.stufenhinweis.set_visible(not stufe or gross is not None)
        self.stufenhinweis.set_label(
            tr("Dein Monitor hat {b} × {h} Bildpunkte und vergrößert 1080p. Schärfer ist WQHD.").format(
                b=gross.breite, h=gross.hoehe)
            if gross else
            tr("Keine Stufe gewählt: Es gilt Breitbild 16:9 mit der Ausgabegröße unter „Erweitert“.")
            if e.breitbild else
            tr("Keine Stufe gewählt: Es gilt 4:3 mit der Ausgabegröße unter „Erweitert“.")
        )
        self.maus.set_active(e.maus)
        self.namen.set_active(e.spielstaende)
        self.tag_nacht.set_active(e.tag_nacht)
        self.vollbild.set_active(e.vollbild)
        moeglich = self._hd_moeglich()
        self.hd.knopf.set_sensitive(moeglich)
        self.hd.beschreiben(tr("Doppelte Auflösung") if moeglich else tr("Pakete fehlen, siehe Erweitert"))

        eintraege = uebersetzt(MONITORE) + [(m.auswahl, m.text) for m in self.monitore]
        if e.monitor not in [x for x, _ in eintraege]:
            angeschlossen = kern.monitor_angeschlossen(e.monitor, self.monitore)
            zusatz = "" if angeschlossen else " " + tr("(nicht angeschlossen)")
            eintraege.append((e.monitor, f"{e.monitor}{zusatz}"))
        self.monitor.setzen(eintraege, e.monitor)
        if w.monitor != e.monitor:
            self.monitor.set_subtitle(tr("Nicht angeschlossen, es gilt der größte Monitor"))
        else:
            self.monitor.set_subtitle(tr("Hier erscheint das Spiel"))
        self.sprache.setzen(uebersetzt(SPRACHE), e.sprache)
        # Während des Spiels bliebe eine Umstellung für das Spiel ohne Wirkung.
        self.sprache.set_sensitive(not (self.lauf or self.startet))
        self.bildrate.setzen(uebersetzt(BILDRATE), e.bildrate)
        self.ausgabe.setzen(uebersetzt(AUSGABE), e.ausgabe)
        self.renderer.setzen(uebersetzt(RENDERER), e.renderer)
        self.filter.setzen(uebersetzt(FILTER), w.filter)
        self.filter.set_sensitive(not w.hd and w.skalierung != "integer")
        self.skalierung.setzen(uebersetzt(SKALIERUNG[:3] if w.hd else SKALIERUNG), w.skalierung)
        self.boden.setzen(uebersetzt(BODEN if self._boden_da() else BODEN_FEHLT), e.hd_boden)
        self.boden.set_sensitive(w.hd)
        self.hd_faktor.setzen(uebersetzt(HD_FAKTOR), e.hd_faktor)
        self.hd_faktor.set_sensitive(w.hd)
        if w.hd_boden != e.hd_boden:
            self.boden.set_subtitle(
                tr(
                    "{datei} fehlt oder ist beschädigt, es gilt der weiche Boden",
                    datei=kern.anzeige(self.p.boden),
                )
            )
        else:
            self.boden.set_subtitle(tr("Aussehen des Geländes und seiner Übergänge"))
        self.pakete.setzen(
            self._paketliste(), str(lage.hd.ordner) if lage and lage.hd else ""
        )
        self.pakete.set_sensitive(lage is not None and lage.hd is not None)
        if w.hd:
            grund = tr("Mit HD bleibt der Kantenfilter aus und „Ganzzahlig“ entfällt: Beides passt nur zur Originalgrafik.")
        elif w.skalierung == "integer":
            grund = tr("Bei ganzzahliger Skalierung bleibt der Kantenfilter aus. HD-Boden wirkt nur mit HD-Grafik.")
        else:
            grund = tr("HD-Boden wirkt nur mit HD-Grafik.")
        self.grafik_gruppe.set_description(grund)

        self.hd_zeile.set_subtitle(self._hd_text())
        self.spiel_zeile.set_subtitle(self._spiel_text())
        self.befehl_zeile.set_subtitle(self._befehl())
        unbekannt = lage is not None and lage.spiel is not None and not lage.exe_bekannt
        self.komfort.set_description(
            tr("Diese S3.EXE ist eine unbekannte Fassung. HD und Komfort können wirkungslos bleiben.")
            if unbekannt else None
        )
        self._stand()
        self._still = False

    def _hd_text(self) -> str:
        if self.lage is None:
            return tr("Wird geprüft …")
        hd = self.lage.hd
        verloren = self.e.hd_ordner and (hd is None or hd.ordner != Path(self.e.hd_ordner))
        vorweg = tr("Im gewählten Ordner liegen keine Pakete mehr.") + "\n" if verloren else ""
        if hd is None:
            return vorweg + tr("Nicht gefunden. HD ist gesperrt, bis du einen Ordner mit Paketen (.s3hd) wählst.")
        return f"{vorweg}{kern.anzeige(hd.ordner)}\n{hd.text}"

    def _spiel_text(self) -> str:
        if self.lage is None:
            return tr("Wird geprüft …")
        return kern.anzeige(self.lage.spiel) if self.lage.spiel else tr("Nicht gefunden")

    def _stand(self) -> None:
        """Statustext, Startsperre und das Banner für fehlende Dateien."""
        lage = self.lage
        if self.lauf or self.startet:
            status = tr("Das Spiel läuft") if self.lauf else tr("Spiel startet …")
        elif lage is None:
            status = tr("Dateien werden geprüft …")
        elif not lage.programm:
            status = tr("Spielprogramm fehlt")
        elif lage.spiel is None:
            status = tr("Spieldateien fehlen")
        elif self.laeuft_fremd:
            status = tr("Das Spiel läuft bereits")
        elif lage.hd is None:
            status = tr("Spiel gefunden, HD-Pakete fehlen")
        elif self.e.hd and self.e.hd_boden == "eigen" and lage.boden is None:
            status = tr("Neuer HD-Boden fehlt, es gilt der weiche")
        elif lage.hd.vollstaendig:
            status = tr("Spiel und HD-Pakete gefunden")
        else:
            status = tr("Spiel gefunden, HD-Pakete unvollständig")
        self.status.set_label(status)
        frei = not (self.lauf or self.startet or self.laeuft_fremd)
        self.startknopf.set_sensitive(frei and lage is not None and lage.startbereit)

        if lage is None or lage.startbereit:
            self.fehlt.schliessen()
        elif not self.p.skript.is_file():
            self.fehlt.zeigen(
                tr("Startskript nicht gefunden"),
                tr(
                    "Es fehlt {datei}. Hole die Datei aus dem Projekt zurück.",
                    datei=kern.anzeige(self.p.skript),
                ),
                [(tr("Erneut _prüfen"), self.pruefen)],
            )
        elif not lage.programm:
            self.fehlt.zeigen(
                tr("Spielprogramm nicht gefunden"),
                tr(
                    "Baue es im Ordner dieses Repositorys, wie in s3/README.md beschrieben: erst "
                    "tools/lift_s3.sh mit deinem Spielordner, dann\n{befehl}",
                    befehl=BAUBEFEHL,
                ),
                [
                    (tr("Baubefehl _kopieren"), lambda: self._kopieren(BAUBEFEHL, tr("Baubefehl kopiert"))),
                    (tr("Erneut _prüfen"), self.pruefen),
                ],
            )
        else:
            self.fehlt.zeigen(
                tr("Spieldateien nicht gefunden"),
                tr("Wähle den Ordner, in dem dein Spiel installiert ist. Darin liegt die Datei S3.EXE."),
                [(tr("Spielordner _wählen"), self._spiel_waehlen), (tr("Erneut _prüfen"), self.pruefen)],
            )

    def melden(self, inhalt: str) -> Adw.Toast:
        toast = Adw.Toast(title=inhalt, use_markup=False)
        self.toasts.add_toast(toast)
        return toast

    # --- Einstellungen ---------------------------------------------------

    def _karte_verbinden(self, karte: Karte, **werte) -> None:
        # Nur auf das Anwählen hören: Das Abwählen meldet GTK mitten im Umschalten der
        # anderen Karte, ein set_active von dort lässt deren Auswahlpunkt verschwinden.
        karte.knopf.connect("toggled", lambda k: k.get_active() and self._umgestellt(**werte))

    def _umgestellt(self, **werte) -> None:
        if not self._still:
            self._uebernehmen(replace(self.e, **werte))

    def _uebernehmen(self, e: kern.Einstellungen) -> None:
        if e == self.e:
            return
        self.e = e
        if self._defekt_sichern:
            kern.sichern(self.p.einstellungen)
            self._defekt_sichern = False
        try:
            kern.speichern(self.p.einstellungen, e)
        except OSError as fehler:
            self.melden(tr("Einstellungen nicht gespeichert: {grund}", grund=fehler.strerror))
        self._zeigen()

    def _zuruecksetzen(self) -> None:
        vorher = self.e
        self._uebernehmen(
            replace(
                kern.ORIGINAL, hd_ordner=vorher.hd_ordner, spielordner=vorher.spielordner,
                sprache=vorher.sprache,
            )
        )
        toast = self.melden(tr("Alles auf Original zurückgesetzt"))
        toast.set_button_label(tr("_Rückgängig"))
        toast.connect("button-clicked", lambda _t: self._uebernehmen(replace(vorher, sprache=self.e.sprache)))

    def _befehl(self) -> str:
        lage = self.lage
        hd = lage.hd.ordner if lage and lage.hd else None
        return kern.befehl_text(
            self._wirksam(), self.p, lage.spiel if lage else None, hd,
            boden=lage.boden if lage else None,
        )

    def _kopieren(self, inhalt: str, meldung: str) -> None:
        self.get_clipboard().set(inhalt)
        self.melden(meldung)

    def _befehl_kopieren(self) -> None:
        self._kopieren(self._befehl(), tr("Startbefehl kopiert"))

    def _protokoll_oeffnen(self) -> None:
        if not self.p.protokoll.is_file():
            self.melden(tr("Es gibt noch kein Protokoll. Es entsteht beim ersten Start."))
            return

        def fertig(quelle, ergebnis):
            try:
                quelle.launch_finish(ergebnis)
            except GLib.Error as fehler:
                if not fehler.matches(Gtk.DialogError.quark(), Gtk.DialogError.DISMISSED):
                    self.melden(tr("Das Protokoll ließ sich nicht öffnen"))

        datei = Gio.File.new_for_path(str(self.p.protokoll))
        Gtk.FileLauncher.new(datei).launch(self, None, fertig)

    def _ordner_waehlen(self, titel: str, beginn: Path | None, aufruf) -> None:
        dialog = Gtk.FileDialog(title=titel, modal=True)
        if beginn and beginn.is_dir():
            dialog.set_initial_folder(Gio.File.new_for_path(str(beginn)))

        def fertig(quelle, ergebnis):
            try:
                datei = quelle.select_folder_finish(ergebnis)
            except GLib.Error:
                return
            if datei and datei.get_path():
                aufruf(Path(datei.get_path()))
            else:
                self.melden(tr("Dieser Ordner ist nicht auf diesem Rechner erreichbar"))

        dialog.select_folder(self, None, fertig)

    def _hd_waehlen(self) -> None:
        beginn = self.lage.hd.ordner if self.lage and self.lage.hd else None
        self._ordner_waehlen(tr("Ordner mit HD-Paketen wählen"), beginn, self.hd_ordner_setzen)

    def hd_ordner_setzen(self, ordner: Path) -> None:
        hd = kern.hd_pruefen(ordner)
        if hd is None:
            self.melden(tr("In diesem Ordner liegen keine HD-Pakete (.s3hd)"))
            return
        if self.lage is not None:
            self.lage = replace(self.lage, hd=hd)
        self._uebernehmen(replace(self.e, hd_ordner=str(ordner)))
        self.pruefen()

    def _spiel_waehlen(self) -> None:
        beginn = self.lage.spiel if self.lage else None
        self._ordner_waehlen(tr("Spielordner wählen"), beginn, self.spielordner_setzen)

    def spielordner_setzen(self, ordner: Path) -> None:
        if not kern.spielordner_gueltig(ordner):
            self.melden(tr("In diesem Ordner liegt keine S3.EXE"))
            return
        gewaehlt = "" if ordner == self.p.spiel else str(ordner)
        self._uebernehmen(replace(self.e, spielordner=gewaehlt))
        self.pruefen()

    # --- Prüfung im Hintergrund ------------------------------------------

    def pruefen(self, monitore: bool = False) -> None:
        if self._prueft:
            self._nochmal = True
            return
        self._prueft = True
        e = self.e

        def arbeit():
            lage = kern.lage_pruefen(e, self.p)
            with self._startsperre:
                laeuft = kern.spiel_laeuft(self.p)
            GLib.idle_add(self._geprueft, lage, laeuft)
            if monitore:
                GLib.idle_add(self._monitore_da, kern.monitore_erkennen(self.p.programm))

        if monitore:
            self._zuletzt_monitore = time.monotonic()
        threading.Thread(target=arbeit, daemon=True).start()

    def _geprueft(self, lage: kern.Lage, laeuft: bool) -> bool:
        self._prueft = False
        self.lage = lage
        self.laeuft_fremd = laeuft and not (self.lauf or self.startet)
        self._zeigen()
        if self._nochmal:
            self._nochmal = False
            self.pruefen()
        elif self.laeuft_fremd:
            GLib.timeout_add_seconds(2, self._nachsehen)
        return GLib.SOURCE_REMOVE

    def _nachsehen(self) -> bool:
        if self.laeuft_fremd:
            self.pruefen()
        return GLib.SOURCE_REMOVE

    def _monitore_da(self, monitore: list[kern.Monitor]) -> bool:
        self.monitore_bekannt = True
        if monitore != self.monitore:
            self.monitore = monitore
            self._zeigen()
        return GLib.SOURCE_REMOVE

    def _aktiviert(self, *_):
        if self.is_active() and not (self.lauf or self.startet):
            self.pruefen(monitore=time.monotonic() - self._zuletzt_monitore > 5)

    # --- Spiel -----------------------------------------------------------

    def starten(self, original: bool = False) -> None:
        """original: einmalig ohne HD, die gespeicherte Wahl bleibt."""
        if self.lauf or self.startet or self.laeuft_fremd:
            return
        self.startet = True
        self.absturz.schliessen()
        self._stand()
        self.app.hold()
        e = replace(self.e, hd=False) if original else self.e

        def arbeit():
            try:
                lage = kern.lage_pruefen(e, self.p)
                if not lage.startbereit:
                    GLib.idle_add(self._nicht_gestartet, None)
                    return
                # Der gewählte Monitor kann seit der letzten Abfrage abgezogen sein.
                fest = e.monitor in ("largest", "primary")
                monitore = [] if fest else kern.monitore_erkennen(self.p.programm)
                with self._startsperre:
                    lauf = kern.starten(
                        kern.wirksam(e, lage.hd is not None, monitore, lage.boden is not None),
                        self.p, lage,
                    )
            except (OSError, kern.SpielLaeuft) as fehler:
                GLib.idle_add(self._nicht_gestartet, fehler)
                return
            GLib.idle_add(self._gestartet, lauf)
            while True:
                try:
                    lauf.code = lauf.prozess.wait(30)
                    break
                except subprocess.TimeoutExpired:
                    kern.protokoll_kuerzen(self.p.protokoll)
            GLib.idle_add(self._beendet, lauf, lauf.abgestuerzt)

        threading.Thread(target=arbeit, daemon=True).start()

    def _nicht_gestartet(self, fehler) -> bool:
        self.startet = False
        self.app.release()
        if isinstance(fehler, OSError):
            self._alarm(
                tr("Das Spiel ließ sich nicht starten"),
                fehler.strerror or str(fehler),
                [(tr("_Protokoll öffnen"), self._protokoll_oeffnen)],
            )
        self._stand()
        self.pruefen()
        return GLib.SOURCE_REMOVE

    def _gestartet(self, lauf: kern.Lauf) -> bool:
        self.startet, self.lauf = False, lauf
        self._stand()
        GLib.timeout_add(700, self._ausblenden, lauf)
        return GLib.SOURCE_REMOVE

    def _ausblenden(self, lauf: kern.Lauf) -> bool:
        if self.lauf is lauf:
            self.set_visible(False)
        return GLib.SOURCE_REMOVE

    def _beendet(self, lauf: kern.Lauf, abgestuerzt: bool) -> bool:
        self.lauf = None
        self.app.release()
        if not abgestuerzt:
            self.app.quit()
            return GLib.SOURCE_REMOVE
        self._stand()
        self.ansicht.pop_to_tag("start")
        self.set_visible(True)
        self.present()
        knoepfe = [(tr("_Protokoll öffnen"), self._protokoll_oeffnen)]
        if lauf.hd:
            knoepfe.insert(0, (tr("_Mit Original-Grafik starten"), lambda: self.starten(original=True)))
        self._alarm(
            tr("Das Spiel wurde unerwartet beendet"),
            tr("Das Protokoll zeigt, was zuletzt passiert ist."),
            knoepfe,
        )
        self.pruefen()
        return GLib.SOURCE_REMOVE

    def _alarm(self, titel: str, inhalt: str, knoepfe) -> None:
        self.absturz.zeigen(titel, inhalt, knoepfe)
        self.rollbereich.get_vadjustment().set_value(0)
        self.absturz.knoepfe.get_first_child().grab_focus()

    def _schliessen(self, *_) -> bool:
        if self.lauf or self.startet:
            # Bis zum Spielende weiterlaufen, um einen Absturz melden zu können.
            self.set_visible(False)
            return True
        return False


class Launcher(Adw.Application):
    __gtype_name__ = "S3Launcher"

    def __init__(self, pfade: kern.Pfade, flags=Gio.ApplicationFlags.DEFAULT_FLAGS):
        super().__init__(application_id=KENNUNG, flags=flags)
        self.pfade = pfade
        self.fenster: Fenster | None = None

    def do_startup(self):
        Adw.Application.do_startup(self)
        stil = Gtk.CssProvider()
        stil.load_from_path(str(HIER / "stil.css"))
        Gtk.StyleContext.add_provider_for_display(
            Gdk.Display.get_default(), stil, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

    def do_activate(self):
        if self.fenster is None:
            self.fenster = Fenster(self, self.pfade)
        self.fenster.present()


def main(argv: list[str]) -> int:
    GLib.set_application_name(NAME)
    # Für Tests: eigenes Fenster, auch wenn schon ein Launcher offen ist.
    eigenes = os.environ.get("S3_LAUNCHER_EIGENES_FENSTER") == "1"
    flags = Gio.ApplicationFlags.NON_UNIQUE if eigenes else Gio.ApplicationFlags.DEFAULT_FLAGS
    return Launcher(kern.Pfade.ermitteln(HIER.parents[1]), flags).run(argv)
