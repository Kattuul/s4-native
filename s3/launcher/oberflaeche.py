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

FILTER = (
    ("none", merken("Aus")), ("scale2x", merken("Leicht (Scale2x)")), ("hq2x", merken("Stark (HQ2x)")),
)
SKALIERUNG = (
    ("pixelart", merken("Pixelgrafik")),
    ("linear", merken("Weich")),
    ("nearest", merken("Hart")),
    ("integer", merken("Ganzzahlig")),
)
BODEN = (("soft", merken("Weich")), ("hard", merken("Hart")), ("eigen", merken("Neu gestaltet")))
BODEN_FEHLT = (*BODEN[:2], ("eigen", merken("Neu (fehlt)")))
VOELKER = (
    ("alle", merken("Alle Völker")), ("roemer", merken("Römer")), ("aegypter", merken("Ägypter")),
    ("asiaten", merken("Asiaten")), ("amazonen", merken("Amazonen")),
)
BILDRATE = (("auto", merken("Wie der Monitor")), ("60", merken("60 Hz wie bisher")))
BILDRATE_HZ = merken("Wie der Monitor ({hz} Hz)")
RENDERER = (
    ("auto", merken("Automatisch")),
    ("opengl", merken("OpenGL")),
    ("vulkan", merken("Vulkan")),
    ("gpu", merken("SDL-GPU")),
    ("software", merken("Software")),
)
AUSGABE = (
    ("auto", merken("Automatisch")), ("1920x1080", merken("Full HD (1920 × 1080)")),
    ("2560x1440", merken("WQHD (2560 × 1440)")), ("3840x2160", merken("4K (3840 × 2160)")),
)
HD_FAKTOR = (("2", merken("2× (für WQHD)")), ("3", merken("3× (für 4K)")))
PROJEKT = "https://github.com/Kattuul/terra-renovata"
MONITORE = (("largest", merken("Größter Monitor")), ("primary", merken("Immer der Hauptmonitor")))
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
    """Dekoratives SVG ohne Verzerrung: füllt seine Fläche oder passt ganz hinein."""

    __gtype_name__ = "S3Bild"

    def __init__(self, breite: int, hoehe: int, ganz: bool = False, **eigenschaften):
        super().__init__(
            accessible_role=Gtk.AccessibleRole.PRESENTATION,
            overflow=Gtk.Overflow.HIDDEN,
            **eigenschaften,
        )
        self.masse = (breite, hoehe)
        self.ganz = ganz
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
        faktor = (min if self.ganz else max)(b / tb, h / th)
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
    """Auswahlkarte: Bild, Radioknopf mit Titel, Untertitel und eine Marke wie „Empfohlen“.

    Große Karten zeigen die Marke neben dem Titel, kleine unter dem Untertitel.
    """

    __gtype_name__ = "S3Karte"

    def __init__(self, titel: str, untertitel: str, bild: str, gruppe: "Karte | None", klein: bool = False,
                 pixelbreite: int = 1120):
        super().__init__(orientation=Gtk.Orientation.VERTICAL, overflow=Gtk.Overflow.HIDDEN, hexpand=True)
        self.add_css_class("card")
        self.add_css_class("karte")
        self.name = titel.replace("_", "")
        self.klein = klein
        self.bild = Bild(0, 0, ganz=klein)
        self.bild.laden(bild, 288 if klein else pixelbreite)
        self.append(self.bild)
        inhalt = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, hexpand=True, spacing=2,
            margin_top=8, margin_bottom=10, margin_start=10, margin_end=10,
        )
        self.inhalt = inhalt
        self.knopf = Gtk.CheckButton(hexpand=True)
        beschriftung = text(titel, use_underline=True, margin_start=6)
        beschriftung.set_mnemonic_widget(self.knopf)
        self.knopf.set_child(beschriftung)
        if gruppe:
            self.knopf.set_group(gruppe.knopf)
        self.untertitel = text("", "untertitel", margin_start=4)
        self.marke = text("", "passt" if klein else "pille", visible=False)
        if klein:
            self.untertitel.add_css_class("caption")
            self.marke.add_css_class("caption")
            self.marke.set_margin_start(4)
            kinder = (self.knopf, self.untertitel, self.marke)
        else:
            self.marke.set_valign(Gtk.Align.CENTER)
            kopfreihe = Adw.WrapBox(child_spacing=8, justify=Adw.JustifyMode.SPREAD)
            kopfreihe.append(self.knopf)
            kopfreihe.append(self.marke)
            kinder = (kopfreihe, self.untertitel)
        for kind in kinder:
            inhalt.append(kind)
        self.append(inhalt)
        self.beschreiben(untertitel)
        self.ausrichten(False)
        self.knopf.connect("toggled", self._gewaehlt)
        klick = Gtk.GestureClick()
        klick.connect("released", self._geklickt)
        self.add_controller(klick)

    def beschreiben(self, untertitel: str, marke: str = "") -> None:
        self.untertitel.set_label(untertitel)
        self.untertitel.set_visible(bool(untertitel))
        self.marke.set_label(marke)
        self.marke.set_visible(bool(marke))
        benennen(self.knopf, self.name, f"{untertitel}. {marke}" if marke else untertitel)

    def ausrichten(self, schmal: bool) -> None:
        """schmal: Bild links neben dem Text statt darüber."""
        self.set_orientation(Gtk.Orientation.HORIZONTAL if schmal else Gtk.Orientation.VERTICAL)
        self.inhalt.set_valign(Gtk.Align.CENTER if schmal else Gtk.Align.START)
        if self.klein:
            self.bild.groesse(*((72, 44) if schmal else (72, 48)))
            self.bild.set_margin_top(8 if schmal else 12)
            self.bild.set_margin_bottom(8 if schmal else 0)
            self.bild.set_margin_start(14 if schmal else 0)
        else:
            self.bild.groesse(*((144, 96) if schmal else (160, 108)))

    def _gewaehlt(self, knopf):
        if knopf.get_active():
            self.add_css_class("gewaehlt")
        else:
            self.remove_css_class("gewaehlt")

    def _geklickt(self, *_):
        if self.knopf.is_sensitive():
            self.knopf.grab_focus()
            self.knopf.set_active(True)


class Volkskarte(Karte):
    """Auswahlkarte nur mit Bild und Namen, für die Reihe der Völker."""

    __gtype_name__ = "S3Volkskarte"

    def __init__(self, name: str, volk: str, gruppe: "Karte | None"):
        bild = "alle/voelker.svg" if volk == "alle" else f"{volk}/hd.svg"
        super().__init__(name, "", bild, gruppe, pixelbreite=560)

    def ausrichten(self, schmal: bool) -> None:
        self.bild.groesse(122, 76)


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


def geraetedaten() -> list[tuple[str, int, int, int, str]]:
    """Name, Lage, Bildrate (Millihertz) und Modell (EDID) der Monitore laut GTK."""
    geraete = []
    for m in Gdk.Display.get_default().get_monitors():
        lage = m.get_geometry()
        name, modell = m.get_description() or "", m.get_model() or ""
        geraete.append((name, lage.x, lage.y, m.get_refresh_rate(), modell.strip()))
    return geraete


class Auswahlzeile(Adw.ComboRow):
    """ComboRow über Paare aus gespeichertem Wert und Beschriftung."""

    __gtype_name__ = "S3Auswahlzeile"

    def __init__(self, titel: str, untertitel: str, eintraege, geaendert):
        super().__init__(title=titel, subtitle=untertitel, use_underline=True)
        self.eintraege = ()
        self._still = self._meldet = False
        self._offen = None
        self._geaendert = geaendert
        untertitel_ansagen(self)
        self.setzen(eintraege, eintraege[0][0])
        self.connect("notify::selected", self._gewaehlt)

    def setzen(self, eintraege, wert: str) -> None:
        if self._meldet and tuple(eintraege) != self.eintraege:
            # libadwaita stürzt ab, wenn die Liste wechselt, während es noch die Auswahl meldet.
            self._offen = (eintraege, wert)
            GLib.idle_add(self._nachholen)
            return
        self._offen = None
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
            self._meldet = True
            try:
                self._geaendert(self.eintraege[stelle][0])
            finally:
                self._meldet = False

    def _nachholen(self) -> bool:
        if self._offen:
            self.setzen(*self._offen)
        return GLib.SOURCE_REMOVE


class Fenster(Adw.ApplicationWindow):
    __gtype_name__ = "S3LauncherFenster"

    def __init__(self, app: Adw.Application, pfade: kern.Pfade):
        super().__init__(application=app, title=NAME, default_width=760, default_height=880)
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
        self.ansicht_gezeigt = ""
        self.stil.connect("notify::dark", self._farben)
        self.stil.connect("notify::high-contrast", self._farben)
        # GTK blendet den Fokus nach einigen Sekunden aus; hier bleibt er bis zum nächsten Klick sichtbar.
        self.set_focus_visible(False)
        self.connect("notify::focus-visible", self._tastatur_benutzt)
        self.mausklick = Gtk.GestureClick(button=0, propagation_phase=Gtk.PropagationPhase.CAPTURE)
        self.mausklick.connect("pressed", self._maus_benutzt)
        self.add_controller(self.mausklick)
        self.get_settings().connect("notify::gtk-xft-dpi", self._textgroesse)
        self._farben()
        self._umbrueche()
        self._anordnen()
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
        self.kopfbild = Kopfbild(0, 132)
        self.kopftitel = Gtk.Label(
            label=NAME, xalign=0, ellipsize=Pango.EllipsizeMode.END,
            accessible_role=Gtk.AccessibleRole.HEADING,
        )
        self.kopftitel.add_css_class("kopftitel")
        self.kopfzusatz = Gtk.Label(
            label=tr("für Die Siedler III"), xalign=0, ellipsize=Pango.EllipsizeMode.END,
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

        self.volk = "alle"
        self.original = Karte(
            tr("_Original"), tr("Die unveränderte Grafik von früher, mit sichtbaren Pixeln"), "alle/original.svg", None,
        )
        self.hd = Karte(
            tr("_Modernisiert"), tr("Schärfer und mit mehr Details (HD)"), "alle/hd.svg", self.original
        )
        erste = Karte(
            tr("K_lassisch"), tr("Fast quadratisches Bild wie auf alten Monitoren (4:3)"),
            "alle/bild-klassisch.svg", None, klein=True,
        )
        self.stufen = {
            "original": erste,
            "1080p": Karte(tr("_Full HD"), "1920 × 1080", "alle/bild-fullhd.svg", erste, klein=True),
            "wqhd": Karte(tr("_WQHD"), "2560 × 1440", "alle/bild-wqhd.svg", erste, klein=True),
            "4k": Karte(tr("_4K"), "3840 × 2160", "alle/bild-4k.svg", erste, klein=True),
        }
        self.stufenhinweis = text("", "tipp")
        jederzeit = text(
            tr("Du kannst das jederzeit ändern, deine Spielstände bleiben erhalten."), "untertitel"
        )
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
        self.komfort = Adw.PreferencesGroup(title=tr("Komfort"))
        self.komfort.add(self.maus)
        self.komfort.add(self.namen)

        inhalt = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, spacing=14,
            margin_top=12, margin_bottom=14, margin_start=24, margin_end=24,
        )
        self.paare: list[Gtk.Box] = []
        self.reihen: list[Gtk.Box] = []
        aufloesung = self._kartengruppe(tr("Wie groß soll das Bild sein?"), *self.stufen.values())
        aufloesung.append(self.stufenhinweis)
        aufloesung.append(jederzeit)
        for kind in (
            self.absturz, self.fehlt, self.hinweis,
            self._kartengruppe(tr("Wie soll das Spiel aussehen?"), self.original, self.hd),
            aufloesung,
            self.komfort,
        ):
            inhalt.append(kind)
        self.rollbereich = Gtk.ScrolledWindow(
            hscrollbar_policy=Gtk.PolicyType.NEVER, vexpand=True,
            child=Adw.Clamp(child=inhalt, maximum_size=760, tightening_threshold=760),
        )

        erweitert = Gtk.Button(label=tr("_Erweitert"), use_underline=True, valign=Gtk.Align.CENTER)
        erweitert.add_css_class("nebenknopf")
        erweitert.connect("clicked", lambda _k: self.ansicht.push_by_tag("erweitert"))
        self.hell_dunkel = Gtk.Switch(
            valign=Gtk.Align.CENTER, halign=Gtk.Align.START,
            tooltip_text=tr("Dunkle Ansicht"),
        )
        self.hell_dunkel.add_css_class("tagnacht")
        benennen(self.hell_dunkel, tr("Dunkle Ansicht"))
        self.hell_dunkel.connect("notify::active", self._ansicht_gewaehlt)
        self.status = Gtk.Label(
            hexpand=True, wrap=True, wrap_mode=Pango.WrapMode.WORD_CHAR,
            justify=Gtk.Justification.CENTER, accessible_role=Gtk.AccessibleRole.STATUS,
        )
        self.startknopf = Gtk.Button(
            child=Adw.ButtonContent(
                icon_name="media-playback-start-symbolic", label=tr("Spiel _starten"), use_underline=True
            ),
            valign=Gtk.Align.CENTER,
        )
        self.startknopf.add_css_class("suggested-action")
        self.startknopf.add_css_class("startknopf")
        self.startknopf.connect("clicked", lambda _k: self.starten())
        self.fusszeile = Gtk.Box(spacing=12)
        self.fusszeile.append(erweitert)
        self.fusszeile.append(self.hell_dunkel)
        self.fusszeile.append(self.status)
        self.fusszeile.append(self.startknopf)
        self.erweitertknopf = erweitert
        self.fuss = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        self.fuss.add_css_class("fuss")
        self.fusszeile_oben = Gtk.Box(spacing=12, visible=False)
        self.fuss.append(self.fusszeile_oben)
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
        reihen = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12, homogeneous=True)
        self.reihen.append(reihen)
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
            tr("_Ausgabegröße"), tr("Folgt der Bildgröße auf der Startseite, nur für Sonderfälle ändern"),
            AUSGABE, "ausgabe",
        )
        self.renderer = auswahl(
            tr("Grafik_schnittstelle"), tr("Nur ändern, wenn das Bild fehlerhaft ist"), RENDERER, "renderer"
        )
        self.filter = auswahl(
            tr("_Kanten glätten"), tr("Macht die Treppenstufen der Originalgrafik weicher"), FILTER, "filter"
        )
        self.skalierung = auswahl(
            tr("Ver_größerung"), tr("So wird das Bild auf Monitorgröße gebracht"), SKALIERUNG, "skalierung"
        )
        self.boden = auswahl(tr("HD-B_oden"), "", BODEN, "hd_boden")
        self.hd_faktor = auswahl(
            tr("HD-De_tailstufe"), "", HD_FAKTOR, "hd_faktor",
        )
        self.pakete = Auswahlzeile(
            tr("HD-_Pakete"), "", (("", tr("Keine gefunden")),), lambda wert: self.hd_ordner_setzen(Path(wert)),
        )
        self.hd_knopf = Gtk.Button(label=tr("Ordner _wählen"), use_underline=True, valign=Gtk.Align.CENTER)
        self.hd_knopf.connect("clicked", lambda _k: self._hd_waehlen())
        self.pakete.add_suffix(self.hd_knopf)
        benennen(self.hd_knopf, tr("Ordner mit HD-Paketen wählen"))
        self.befehl_zeile = knopfzeile(
            tr("Befehl"), "", tr("Kop_ieren"), self._befehl_kopieren, tr("Startbefehl kopieren")
        )
        self.spiel_zeile = knopfzeile(
            tr("Spieldateien"), "", tr("Ordner wä_hlen"), self._spiel_waehlen, tr("Spielordner wählen")
        )
        self.protokoll_zeile = knopfzeile(
            tr("Protokoll"), kern.anzeige(self.p.protokoll), tr("Ö_ffnen"), self._protokoll_oeffnen,
            tr("Protokoll öffnen"),
        )
        zurueck = knopfzeile(
            tr("Alles zurücksetzen"), tr("Spielstände, Ordner und Sprache bleiben erhalten"), tr("_Zurücksetzen"),
            self._zuruecksetzen, tr("Alles zurücksetzen"),
        )

        lizenz = knopfzeile(
            tr("Lizenz"), tr("MIT-Lizenz, © 2026 rengare und Kattuul. Sie gilt nicht für das Spiel."), tr("Lesen"),
            lambda: self._netz_oeffnen(f"{PROJEKT}/blob/main/LICENSE"), tr("Lizenz im Browser lesen"),
        )
        rechtliches = knopfzeile(
            tr("Rechtliche Hinweise"), tr("Auch zu Bestandteilen anderer Projekte und deren Lizenzen"), tr("Lesen"),
            lambda: self._netz_oeffnen(f"{PROJEKT}/blob/main/{tr('docs/LEGAL.md')}"),
            tr("Rechtliche Hinweise im Browser lesen"),
        )
        self.projekt_zeile = knopfzeile(
            tr("Repository"), PROJEKT, tr("Öffnen"), lambda: self._netz_oeffnen(PROJEKT),
            tr("Repository im Browser öffnen"),
        )
        self.projekt_zeile.set_subtitle_selectable(True)

        fachleute = Adw.ExpanderRow(
            title=tr("Startbefehl"), subtitle=tr("Für Fachleute: startet das Spiel ohne den Launcher")
        )
        untertitel_ansagen(fachleute)
        fachleute.update_property([Gtk.AccessibleProperty.LABEL], [fachleute.get_title()])
        fachleute.add_row(self.befehl_zeile)

        # Nennt beide Sprachen, damit die Zeile auch in der falschen zu finden ist.
        self.sprache = Auswahlzeile(
            tr("Sp_rache (Language)"), tr("Für den Launcher und die Meldungen des Spielprogramms"),
            uebersetzt(SPRACHE), self._sprache_waehlen,
        )

        self.volkkarten: dict[str, Karte] = {}
        voelker = Adw.WrapBox(
            child_spacing=12, line_spacing=12, justify=Adw.JustifyMode.FILL, line_homogeneous=True,
            accessible_role=Gtk.AccessibleRole.RADIO_GROUP,
        )
        benennen(voelker, tr("Lieblingsvolk"))
        for volk, name in uebersetzt(VOELKER):
            karte = Volkskarte(name, volk, self.volkkarten.get("alle"))
            self._karte_verbinden(karte, volk=volk)
            self.volkkarten[volk] = karte
            voelker.append(karte)

        self.tag_nacht = self._schalter(
            tr("Tag und _Nacht"), tr("Nachts wird die Karte dunkler und bläulich. Ein Tag dauert etwa 8 Minuten."),
            "tag_nacht",
        )
        vorschau = Bild(72, 48, valign=Gtk.Align.CENTER, margin_top=8, margin_bottom=8)
        vorschau.add_css_class("vorschau")
        vorschau.laden("tag-nacht.svg", 288)
        self.tag_nacht.add_prefix(vorschau)
        self.experimentell = Adw.PreferencesGroup(title=tr("Experimentell"))

        # Gleich breit wie die Startseite; Adw.PreferencesPage wäre auf 600 Pixel begrenzt.
        seite = Gtk.Box(
            orientation=Gtk.Orientation.VERTICAL, spacing=24,
            margin_top=12, margin_bottom=24, margin_start=24, margin_end=24,
        )
        self.grafik_gruppe = Adw.PreferencesGroup(title=tr("Grafik"))
        for gruppe, zeilen in (
            (
                Adw.PreferencesGroup(
                    title=tr("Lieblingsvolk"),
                    description=tr("Bestimmt Bilder und Farben im Launcher, nicht dein Volk im Spiel."),
                ),
                (voelker,),
            ),
            (Adw.PreferencesGroup(title=tr("Bildschirm")), (self.monitor, self.vollbild, self.bildrate, self.ausgabe)),
            (self.grafik_gruppe, (
                self.filter, self.skalierung, self.boden, self.pakete, self.hd_faktor,
            )),
            (Adw.PreferencesGroup(title=tr("Sprache")), (self.sprache,)),
            (self.experimentell, (self.tag_nacht,)),
            (
                Adw.PreferencesGroup(title=tr("Hilfe bei Problemen")),
                (self.renderer, self.spiel_zeile, self.protokoll_zeile, fachleute, zurueck),
            ),
            (
                Adw.PreferencesGroup(
                    title=tr("Über Terra Renovata"),
                    description=tr(
                        "Inoffizielles Projekt ohne Verbindung zu Ubisoft oder Blue Byte. "
                        "„Die Siedler“ ist eine Marke der Rechteinhaber."
                    ),
                ),
                (lizenz, rechtliches, self.projekt_zeile),
            ),
        ):
            for zeile in zeilen:
                gruppe.add(zeile)
            seite.append(gruppe)
        rahmen = Adw.ToolbarView(content=Gtk.ScrolledWindow(
            hscrollbar_policy=Gtk.PolicyType.NEVER, vexpand=True,
            child=Adw.Clamp(child=seite, maximum_size=760, tightening_threshold=760),
        ))
        rahmen.add_top_bar(Adw.HeaderBar())
        return Adw.NavigationPage(title=tr("Erweitert"), tag="erweitert", child=rahmen)

    # --- Darstellung -----------------------------------------------------

    def _farben(self, *_):
        dunkel = self.stil.get_dark()
        self.kopfbild.laden(f"{self.volk}/kopf-{'dunkel' if dunkel else 'hell'}.svg", 2 * Kopfbild.BREITE)
        self.kopf.set_css_classes(["kopf", "dunkel" if dunkel else "hell"])
        self.hell_dunkel.set_active(dunkel)
        for klasse, an in (("dunkel", dunkel), ("hell", not dunkel)):
            (self.add_css_class if an else self.remove_css_class)(klasse)
        (self.add_css_class if self.stil.get_high_contrast() else self.remove_css_class)("kontrast")

    def _tastatur_benutzt(self, *_):
        if self.get_focus_visible():
            self.add_css_class("tastatur")

    def _maus_benutzt(self, *_):
        self.set_focus_visible(False)
        self.remove_css_class("tastatur")

    def _ansicht_gewaehlt(self, schalter, _eigenschaft):
        dunkel = schalter.get_active()
        if dunkel == self.stil.get_dark():
            return
        # Passt die Wahl zum System, folgt der Launcher ihm wieder.
        self.stil.set_color_scheme(Adw.ColorScheme.DEFAULT)
        if self.stil.get_dark() == dunkel:
            ansicht = "system"
        else:
            ansicht = "dunkel" if dunkel else "hell"
        self._ansicht_zeigen(ansicht)
        self._umgestellt(ansicht=ansicht)

    def _ansicht_zeigen(self, ansicht: str) -> None:
        self.ansicht_gezeigt = ansicht
        self.stil.set_color_scheme({
            "system": Adw.ColorScheme.DEFAULT,
            "hell": Adw.ColorScheme.FORCE_LIGHT,
            "dunkel": Adw.ColorScheme.FORCE_DARK,
        }[ansicht])

    def _volk_zeigen(self, volk: str) -> None:
        if volk == self.volk:
            return
        self.remove_css_class(self.volk)
        self.volk = volk
        self.add_css_class(volk)
        self.original.bild.laden(f"{volk}/original.svg", 1120)
        self.hd.bild.laden(f"{volk}/hd.svg", 1120)
        for stufe, name in (("original", "klassisch"), ("1080p", "fullhd"), ("wqhd", "wqhd"), ("4k", "4k")):
            self.stufen[stufe].bild.laden(f"{volk}/bild-{name}.svg", 288)
        self._farben()

    def _umbrueche(self):
        # Es gilt immer nur ein Umbruch, der zuletzt passende.
        self.umbruch = {}
        for bedingung, lage in (
            ("max-height: 640px", (4, True)),
            ("max-width: 620sp", (2, False)),
            ("max-width: 620sp and max-height: 640px", (2, True)),
            ("max-width: 560sp", (1, False)),
            ("max-width: 560sp and max-height: 640px", (1, True)),
        ):
            b = Adw.Breakpoint.new(Adw.BreakpointCondition.parse(bedingung))
            self.umbruch[b] = lage
            self.add_breakpoint(b)
        self.connect("notify::current-breakpoint", self._anordnen)

    def _anordnen(self, *_):
        """Karten je Reihe: 4 im breiten Fenster, sonst 2 oder 1."""
        spalten, niedrig = self.umbruch.get(self.get_current_breakpoint(), (4, False))
        schmal = spalten == 1
        for reihen in self.reihen:
            reihen.set_orientation(
                Gtk.Orientation.HORIZONTAL if spalten == 4 else Gtk.Orientation.VERTICAL
            )
        for paar in self.paare:
            paar.set_orientation(
                Gtk.Orientation.VERTICAL if schmal else Gtk.Orientation.HORIZONTAL
            )
            for karte in paar.karten:
                karte.ausrichten(schmal)
        self.kopfbild.groesse(0, 96 if niedrig else 132)
        self.kopftext.set_margin_top(14 if niedrig else 0)
        # Hebt den Zusatz über den dunkleren Hügel im Kopfbild.
        self.kopftext.set_margin_bottom(0 if niedrig else 4 if schmal else 24)
        (self.kopftext.add_css_class if schmal else self.kopftext.remove_css_class)("schmal")
        self.kopfzusatz.set_visible(not niedrig)
        # Im schmalen Fenster stehen Schalter und Status über den Knöpfen.
        if schmal and self.status.get_parent() is self.fusszeile:
            for kind in (self.hell_dunkel, self.status):
                self.fusszeile.remove(kind)
                self.fusszeile_oben.append(kind)
        elif not schmal and self.status.get_parent() is self.fusszeile_oben:
            for kind in (self.status, self.hell_dunkel):
                self.fusszeile_oben.remove(kind)
                self.fusszeile.insert_child_after(kind, self.erweitertknopf)
        self.fusszeile_oben.set_visible(schmal)
        self.erweitertknopf.set_hexpand(schmal)
        self.erweitertknopf.set_halign(Gtk.Align.START)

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
        tipp = self._stufentipp(w)
        self.stufenhinweis.set_visible(bool(tipp))
        self.stufenhinweis.set_label(tipp)
        passend = kern.passende_stufe(w, self.monitore)
        for name, karte in self.stufen.items():
            karte.beschreiben(
                karte.untertitel.get_label(), tr("Passt zu deinem Monitor") if name == passend else ""
            )
        self.maus.set_active(e.maus)
        self.namen.set_active(e.spielstaende)
        self.tag_nacht.set_active(e.tag_nacht)
        self.vollbild.set_active(e.vollbild)
        moeglich = self._hd_moeglich()
        self.hd.knopf.set_sensitive(moeglich)
        if moeglich:
            self.hd.beschreiben(tr("Schärfer und mit mehr Details (HD)"), tr("Empfohlen"))
        else:
            self.hd.beschreiben(tr("Dafür fehlen die HD-Pakete. Wähle ihren Ordner unter „Erweitert“."))

        spielmonitor = kern.spielmonitor(w.monitor, self.monitore)
        angeschlossen = w.monitor == e.monitor
        # Der Monitor, den die Einstellung meint („largest“ ist die Vorgabe), steht mit seinem
        # Namen da und behält ihren Wert. „Größter Monitor“ heißt es nur ohne Monitorliste.
        eintraege = [
            (e.monitor if m is spielmonitor and angeschlossen and e.monitor != "primary" else m.auswahl, m.anzeigename)
            for m in self.monitore
        ]
        eintraege += uebersetzt(MONITORE[1:] if self.monitore else MONITORE)
        if e.monitor not in [x for x, _ in eintraege]:
            zusatz = "" if angeschlossen else " " + tr("(nicht angeschlossen)")
            eintraege.append((e.monitor, f"{e.monitor}{zusatz}"))
        self.monitor.setzen(eintraege, e.monitor)
        if not angeschlossen:
            self.monitor.set_subtitle(
                tr("Nicht angeschlossen, das Spiel erscheint auf {name}").format(name=spielmonitor.anzeigename)
            )
        elif spielmonitor:
            self.monitor.set_subtitle(
                tr("Hier erscheint das Spiel, {b} × {h} Bildpunkte").format(b=spielmonitor.breite, h=spielmonitor.hoehe)
            )
        else:
            self.monitor.set_subtitle(tr("Hier erscheint das Spiel"))
        self.sprache.setzen(uebersetzt(SPRACHE), e.sprache)
        # Während des Spiels bliebe eine Umstellung für das Spiel ohne Wirkung.
        self.sprache.set_sensitive(not (self.lauf or self.startet))
        raten = uebersetzt(BILDRATE)
        if spielmonitor and spielmonitor.hz:
            raten[0] = ("auto", tr(BILDRATE_HZ).format(hz=spielmonitor.hz))
        self.bildrate.setzen(raten, e.bildrate)
        self.volkkarten[e.volk].knopf.set_active(True)
        self._volk_zeigen(e.volk)
        if e.ansicht != self.ansicht_gezeigt:
            self._ansicht_zeigen(e.ansicht)
        self.ausgabe.setzen(uebersetzt(AUSGABE), e.ausgabe)
        self.renderer.setzen(uebersetzt(RENDERER), e.renderer)
        self.filter.setzen(uebersetzt(FILTER), w.filter)
        self.filter.set_sensitive(not w.hd and w.skalierung != "integer")
        self.skalierung.setzen(uebersetzt(SKALIERUNG[:3] if w.hd else SKALIERUNG), w.skalierung)
        self.boden.setzen(uebersetzt(BODEN if self._boden_da() else BODEN_FEHLT), e.hd_boden)
        self.boden.set_sensitive(w.hd)
        vorhanden = self._faktoren()
        faktoren = [x for x in HD_FAKTOR if x[0] in vorhanden or x[0] == e.hd_faktor]
        self.hd_faktor.setzen(uebersetzt(faktoren), e.hd_faktor)
        self.hd_faktor.set_sensitive(w.hd and len(faktoren) > 1)
        if e.hd_faktor not in vorhanden:
            self.hd_faktor.set_subtitle(
                tr("Deine Pakete haben eine andere Detailstufe. Es erscheint die vergrößerte Originalgrafik.")
            )
        elif len(faktoren) > 1:
            self.hd_faktor.set_subtitle(tr("3× zeigt auf einem 4K-Monitor mehr Details"))
        else:
            self.hd_faktor.set_subtitle(tr("Deine Pakete enthalten nur diese Stufe"))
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
        if w.hd:
            grund = tr("„Kanten glätten“ und „Ganzzahlig“ gibt es nur mit der Grafik „Original“.")
        elif w.skalierung == "integer":
            grund = tr(
                "Bei ganzzahliger Vergrößerung werden keine Kanten geglättet. "
                "HD-Einstellungen wirken nur mit „Modernisiert“."
            )
        else:
            grund = tr("HD-Einstellungen wirken nur mit „Modernisiert“.")
        self.grafik_gruppe.set_description(grund)

        self.pakete.set_subtitle(self._hd_text())
        self.spiel_zeile.set_subtitle(self._spiel_text())
        self.befehl_zeile.set_subtitle(self._befehl())
        unbekannt = lage is not None and lage.spiel is not None and not lage.exe_bekannt
        self.komfort.set_description(
            tr("Diese S3.EXE ist eine unbekannte Fassung. HD und Komfort können wirkungslos bleiben.")
            if unbekannt else None
        )
        versuch = tr("Noch nicht fertig erprobt. Du kannst es jederzeit wieder ausschalten.")
        if unbekannt:
            versuch += " " + tr("Mit dieser unbekannten S3.EXE kann es wirkungslos bleiben.")
        self.experimentell.set_description(versuch)
        self._stand()
        self._still = False

    def _faktoren(self) -> tuple[str, ...]:
        """HD-Detailstufen der gefundenen Pakete; ohne Pakete gilt die gespeicherte Wahl als passend."""
        hd = self.lage.hd if self.lage else None
        return tuple(map(str, hd.faktoren)) if hd else (self.e.hd_faktor,)

    def _stufentipp(self, w: kern.Einstellungen) -> str:
        """Was zur gewählten Bildgröße zu wissen ist, sonst leer."""
        stufe = kern.stufe(w)
        if not stufe:
            return (
                tr("Die Bildgröße ist unter „Erweitert“ eingestellt, im Breitbild (16:9).") if w.breitbild else
                tr("Die Bildgröße ist unter „Erweitert“ eingestellt, im klassischen Format (4:3).")
            )
        if m := kern.zu_gross(w, self.monitore):
            return tr(
                "Dein Monitor zeigt nur {b} × {h} Bildpunkte. {stufe} bringt dort keinen Vorteil.",
                b=m.breite, h=m.hoehe, stufe=self.stufen[stufe].name,
            )
        if m := kern.zu_klein(w, self.monitore):
            return tr(
                "Dein Monitor hat {b} × {h} Bildpunkte und vergrößert Full HD. Schärfer ist WQHD.",
                b=m.breite, h=m.hoehe,
            )
        if stufe == "4k" and w.hd and w.hd_faktor == "2":
            if "3" in self._faktoren():
                return tr("Mehr Details in 4K: Stelle unter „Erweitert“ die HD-Detailstufe auf 3×.")
            return tr(
                "Die HD-Grafik wird für WQHD berechnet und auf 4K vergrößert. "
                "Echte 4K-Details brauchen HD-Pakete der Stufe 3×."
            )
        return ""

    def _hd_text(self) -> str:
        if self.lage is None:
            return tr("Wird geprüft …")
        hd = self.lage.hd
        verloren = self.e.hd_ordner and (hd is None or hd.ordner != Path(self.e.hd_ordner))
        vorweg = tr("Im gewählten Ordner liegen keine Pakete mehr.") + "\n" if verloren else ""
        if hd is None:
            return vorweg + tr("Wähle den Ordner mit den HD-Paketen (.s3hd), um „Modernisiert“ freizuschalten.")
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
        elif self.e.hd and lage.hd is None:
            status = tr("Bereit, aber ohne HD-Grafik")
        elif self.e.hd and self.e.hd_boden == "eigen" and lage.boden is None:
            status = tr("Bereit, aber der neue HD-Boden fehlt")
        elif self.e.hd and self.e.hd_faktor not in self._faktoren():
            status = tr("Bereit, aber die HD-Detailstufe passt nicht")
        elif self.e.hd and not lage.hd.vollstaendig:
            status = tr("Bereit, aber die HD-Pakete sind unvollständig")
        else:
            status = ""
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
                    (tr("Baubefehl kop_ieren"), lambda: self._kopieren(BAUBEFEHL, tr("Baubefehl kopiert"))),
                    (tr("Erneut _prüfen"), self.pruefen),
                ],
            )
        else:
            self.fehlt.zeigen(
                tr("Spieldateien nicht gefunden"),
                tr("Wähle den Ordner, in dem dein Spiel installiert ist. Darin liegt die Datei S3.EXE."),
                [(tr("Spielordner wä_hlen"), self._spiel_waehlen), (tr("Erneut _prüfen"), self.pruefen)],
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
        toast = self.melden(tr("Alles zurückgesetzt"))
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

    def _netz_oeffnen(self, adresse: str) -> None:
        def fertig(quelle, ergebnis):
            try:
                quelle.launch_finish(ergebnis)
            except GLib.Error as fehler:
                if not fehler.matches(Gtk.DialogError.quark(), Gtk.DialogError.DISMISSED):
                    self.melden(tr("Die Seite ließ sich nicht öffnen"))

        Gtk.UriLauncher.new(adresse).launch(self, None, fertig)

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
        monitore = kern.geraetedaten_zuordnen(monitore, geraetedaten())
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
                [(tr("Pro_tokoll öffnen"), self._protokoll_oeffnen)],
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
        knoepfe = [(tr("Pro_tokoll öffnen"), self._protokoll_oeffnen)]
        if lauf.hd:
            knoepfe.insert(0, (tr("Mit Original_grafik starten"), lambda: self.starten(original=True)))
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
