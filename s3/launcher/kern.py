"""Einstellungen, Startbefehl und Spielüberwachung ohne Oberfläche."""

from __future__ import annotations

import configparser
import errno
import fcntl
import hashlib
import os
import platform
import re
import shlex
import struct
import subprocess
import tempfile
from dataclasses import dataclass, field, fields, replace
from functools import lru_cache
from pathlib import Path
from typing import Mapping, Sequence

from sprache import SPRACHEN, tr

FILTER = ("none", "scale2x", "hq2x")
SKALIERUNG = ("pixelart", "linear", "nearest", "integer")
BILDRATE = ("auto", "60")
ANSICHTEN = ("system", "hell", "dunkel")
VOELKER = ("alle", "roemer", "aegypter", "asiaten", "amazonen")
HD_BODEN = ("soft", "hard", "eigen")
RENDERER = ("auto", "opengl", "vulkan", "gpu", "software")
HD_FAKTOR = ("2", "3")
AUSGABE = ("auto", "1920x1080", "2560x1440", "3840x2160")
# Auflösungsstufen der Startseite: Name zu (Breitbild, Ausgabegröße), wie --preset von s3play.
STUFEN = {
    "original": (False, "auto"),
    "1080p": (True, "1920x1080"),
    "wqhd": (True, "2560x1440"),
    "4k": (True, "3840x2160"),
}

# Dateien, die tools/hd/make_packs.py erzeugt.
HD_DATEIEN = tuple(
    "01 02 03 04 06 10 11 12 13 20 21 22 23 30 31 32 33 36 40 41 42 43 46 48 60 61".split()
)
# Die Fassung der S3.EXE, die s3play kennt (s3/play/src/slotmenu.rs).
EXE_SHA256 = "00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b"

# Kantenlänge in Punkten und Zahl der Geländearten in der Datei mit den Bodenkacheln.
BODEN_KANTE, BODEN_ARTEN = 256, 11
STARTMARKE = "=== Spielstart "
PROTOKOLL_GRENZE = 2 * 1024 * 1024
PROTOKOLL_REST = 512 * 1024


# --- Pfade ---------------------------------------------------------------


def _xdg(env: Mapping[str, str], name: str, ersatz: str) -> Path:
    wert = env.get(name, "")
    if wert and Path(wert).is_absolute():
        return Path(wert)
    return Path(env.get("HOME") or Path.home()) / ersatz


def programm_suchen(wurzel: Path) -> Path:
    """Das gebaute s3play, sonst der Ort, an dem es liegen sollte.

    Von mehreren gebauten Fassungen gilt die neueste, wie in s3-starten.sh.
    """
    ziel = wurzel / "target"
    orte = (
        ziel / "release/s3play",
        ziel / f"{platform.machine()}-unknown-linux-gnu/release/s3play",
    )
    return max(filter(_ausfuehrbar, orte), key=lambda ort: ort.stat().st_mtime_ns, default=orte[0])


def _ausfuehrbar(datei: Path) -> bool:
    return datei.is_file() and os.access(datei, os.X_OK)


@dataclass(frozen=True)
class Pfade:
    """spiel ist der Ordner aus S3_LAUNCHER_SPIEL, ohne die Variable None."""

    skript: Path
    programm: Path
    spiel: Path | None
    einstellungen: Path
    protokoll: Path
    sperre: Path
    hd_orte: tuple[Path, ...]
    boden: Path

    @classmethod
    def ermitteln(cls, wurzel: Path, env: Mapping[str, str] | None = None) -> "Pfade":
        """wurzel ist der Ordner des Repositorys.

        S3_LAUNCHER_* stellt Startskript, Programm und Spielordner um.
        """
        env = os.environ if env is None else env
        zustand = _xdg(env, "XDG_STATE_HOME", ".local/state") / "s3-native"
        daten = _xdg(env, "XDG_DATA_HOME", ".local/share") / "s3-native/hd"
        spiel, hd = env.get("S3_LAUNCHER_SPIEL"), env.get("S3_HD_DIR")
        return cls(
            skript=Path(env.get("S3_LAUNCHER_STARTSKRIPT") or wurzel / "s3/launcher/s3-starten.sh").absolute(),
            programm=Path(env.get("S3_LAUNCHER_PROGRAMM") or programm_suchen(wurzel)).absolute(),
            spiel=Path(spiel).absolute() if spiel else None,
            einstellungen=_xdg(env, "XDG_CONFIG_HOME", ".config")
            / "s3-native/s3-launcher.conf",
            protokoll=zustand / "s3-launcher.log",
            sperre=zustand / "s3-launcher.lock",
            hd_orte=(
                *([Path(hd).absolute()] if hd else []),
                daten,
            ),
            boden=Path(env.get("S3_HD_BODEN") or daten / "ground.bin").absolute(),
        )


# --- Einstellungen -------------------------------------------------------


@dataclass(frozen=True)
class Einstellungen:
    """Die Vorgaben entsprechen dem Original."""

    hd: bool = False
    breitbild: bool = False
    maus: bool = False
    spielstaende: bool = False
    monitor: str = "largest"
    vollbild: bool = True
    bildrate: str = "auto"
    filter: str = "none"
    skalierung: str = "pixelart"
    hd_boden: str = "soft"
    hd_ordner: str = ""
    spielordner: str = ""
    tag_nacht: bool = False
    sprache: str = "auto"
    renderer: str = "auto"
    hd_faktor: str = "2"
    ausgabe: str = "auto"
    volk: str = "alle"
    ansicht: str = "system"


ORIGINAL = Einstellungen()
_AUSWAHL = {
    "bildrate": BILDRATE,
    "filter": FILTER,
    "skalierung": SKALIERUNG,
    "hd_boden": HD_BODEN,
    "sprache": SPRACHEN,
    "renderer": RENDERER,
    "hd_faktor": HD_FAKTOR,
    "ausgabe": AUSGABE,
    "volk": VOELKER,
    "ansicht": ANSICHTEN,
}
_JA_NEIN = {"ja": True, "nein": False}
_ABSCHNITT = "launcher"


def stufe(e: Einstellungen) -> str | None:
    """Die Auflösungsstufe; None bei einer anderen Kombination, etwa aus älteren Einstellungen."""
    return next((n for n, werte in STUFEN.items() if werte == (e.breitbild, e.ausgabe)), None)


def _wert_lesen(name: str, text: str):
    """Der gelesene Wert; ValueError, wenn er unbekannt ist."""
    if isinstance(getattr(ORIGINAL, name), bool):
        if text.lower() not in _JA_NEIN:
            raise ValueError
        return _JA_NEIN[text.lower()]
    if name in _AUSWAHL and text not in _AUSWAHL[name]:
        raise ValueError
    if any(ord(c) < 32 for c in text):
        raise ValueError
    if name == "monitor" and (not text or text.lower() == "list"):
        raise ValueError
    if name in ("hd_ordner", "spielordner") and text and not Path(text).is_absolute():
        raise ValueError
    return text


def laden(datei: Path) -> tuple[Einstellungen, list[str]]:
    """Liest die Einstellungen; alles Unlesbare ergibt Vorgabe plus Hinweis."""
    leser = configparser.ConfigParser(interpolation=None)
    try:
        leser.read_string(datei.read_bytes().decode("utf-8"))
    except FileNotFoundError:
        return ORIGINAL, []
    except (OSError, UnicodeDecodeError, configparser.Error):
        return ORIGINAL, [
            tr("Die gespeicherten Einstellungen sind nicht lesbar. Es gelten die Vorgaben.")
        ]
    if not leser.has_section(_ABSCHNITT):
        return ORIGINAL, [
            tr("Die gespeicherten Einstellungen sind unvollständig. Es gelten die Vorgaben.")
        ]
    bekannt = {f.name for f in fields(Einstellungen)}
    werte, hinweise = {}, []
    for name, text in leser[_ABSCHNITT].items():
        if name not in bekannt:
            hinweise.append(tr("Unbekannte Einstellung „{name}“ wird nicht beachtet.", name=name))
            continue
        try:
            werte[name] = _wert_lesen(name, text.strip())
        except ValueError:
            hinweise.append(
                tr("Unbekannter Wert „{wert}“ bei „{name}“. Es gilt die Vorgabe.", wert=text.strip(), name=name)
            )
    return replace(ORIGINAL, **werte), hinweise


def speichern(datei: Path, e: Einstellungen) -> None:
    """Schreibt die Einstellungen in einem Zug."""
    schreiber = configparser.ConfigParser(interpolation=None)
    schreiber[_ABSCHNITT] = {
        f.name: ("ja" if w else "nein") if isinstance(w := getattr(e, f.name), bool) else w
        for f in fields(e)
    }
    datei.parent.mkdir(parents=True, exist_ok=True)
    neu = None
    try:
        with tempfile.NamedTemporaryFile(
            "w", encoding="utf-8", dir=datei.parent, prefix=f".{datei.name}.", delete=False
        ) as f:
            neu = Path(f.name)
            schreiber.write(f)
            f.flush()
            os.fsync(f.fileno())
        os.replace(neu, datei)
        neu = None
    finally:
        if neu is not None:
            neu.unlink(missing_ok=True)


def sichern(datei: Path) -> Path | None:
    """Bewahrt eine beanstandete Datei auf, bevor sie überschrieben wird."""
    ziel = datei.with_name(datei.name + ".defekt")
    try:
        os.replace(datei, ziel)
    except OSError:
        return None
    return ziel


# --- Monitore ------------------------------------------------------------


@dataclass(frozen=True)
class Monitor:
    index: int
    name: str
    breite: int
    hoehe: int
    haupt: bool
    auswahl: str = ""
    x: int = 0
    y: int = 0
    hz: int | None = None
    edid: str = ""

    @property
    def anzeigename(self) -> str:
        name = self.edid or self.name or "Monitor"
        if self.auswahl == str(self.index):
            name = f"{self.index + 1}: {name}"
        return name


_MONITOR = re.compile(
    r"^display (\d+): (.*?)\s+(\d+)x(\d+) at (-?\d+)\+(-?\d+)\s*(\(primary\))?\s*$"
)


def monitore_lesen(ausgabe: str) -> list[Monitor]:
    """Wertet `s3play --display list` aus.

    s3play sucht Namen als Teiltext und nimmt den ersten Treffer. Nur ein Name,
    der genau einen Monitor trifft, taugt als Auswahl, sonst der Index.
    """
    roh = [
        Monitor(int(m[1]), m[2].strip(), int(m[3]), int(m[4]), bool(m[7]), x=int(m[5]), y=int(m[6]))
        for m in map(_MONITOR.match, ausgabe.splitlines())
        if m
    ]

    def auswahl(m: Monitor) -> str:
        treffer = sum(m.name.lower() in x.name.lower() for x in roh)
        besonders = m.name.lower() in ("", "list", "primary", "largest")
        eindeutig = treffer == 1 and not besonders and not m.name.isdigit()
        return m.name if eindeutig else str(m.index)

    return [replace(m, auswahl=auswahl(m)) for m in roh]


def monitore_erkennen(programm: Path) -> list[Monitor]:
    """Fragt s3play nach den Monitoren; das Spiel startet dabei nicht."""
    try:
        r = subprocess.run(
            [str(programm), "/", "--display", "list"],
            env=umgebung(ORIGINAL, None),
            stdin=subprocess.DEVNULL,
            capture_output=True,
            timeout=15,
        )
    except (OSError, subprocess.TimeoutExpired):
        return []
    return monitore_lesen(r.stdout.decode("utf-8", "replace"))


def geraetedaten_zuordnen(
    monitore: Sequence[Monitor], geraete: Sequence[tuple[str, int, int, int, str]]
) -> list[Monitor]:
    """Ergänzt Bildrate und Modellname aus der EDID, die s3play nicht nennt.

    geraete: Name, x, y, Bildrate in Millihertz und Modell, wie GTK sie meldet.
    Gleiche Namen trennt die Lage; was nicht eindeutig passt, bleibt ohne Angaben.
    """
    def ergaenzt(m: Monitor) -> Monitor:
        treffer = [r for r in geraete if r[0] == m.name]
        if len(treffer) != 1 or sum(x.name == m.name for x in monitore) != 1:
            treffer = [r for r in treffer or geraete if r[1:3] == (m.x, m.y)]
        if len(treffer) != 1:
            return m
        *_, rate, modell = treffer[0]
        return replace(m, hz=round(rate / 1000) or None, edid=modell)

    neu = [ergaenzt(m) for m in monitore]
    # Tragen zwei Monitore dasselbe Modell, unterscheidet sie nur ihr Name in s3play.
    namen = [m.anzeigename for m in neu]
    return [replace(m, edid="") if namen.count(m.anzeigename) > 1 else m for m in neu]


def monitor_angeschlossen(auswahl: str, monitore: Sequence[Monitor]) -> bool:
    """Ohne Monitorliste gilt jede Auswahl als gültig."""
    if auswahl in ("largest", "primary") or not monitore:
        return True
    if auswahl.isdigit():
        return int(auswahl) < len(monitore)
    return any(auswahl.lower() in m.name.lower() for m in monitore)


def spielmonitor(auswahl: str, monitore: Sequence[Monitor]) -> Monitor | None:
    """Der Monitor, auf dem das Spiel erscheint; None, wenn er nicht bekannt ist.

    Wie in s3play: ohne Hauptmonitor gilt der erste, bei gleicher Größe der letzte.
    """
    if not monitore:
        return None
    if auswahl == "primary":
        return next((m for m in monitore if m.haupt), monitore[0])
    if auswahl.isdigit():
        return next((m for m in monitore if m.index == int(auswahl)), None)
    if auswahl != "largest":
        return next((m for m in monitore if auswahl.lower() in m.name.lower()), None)
    return max(reversed(monitore), key=lambda m: m.breite * m.hoehe)


def passende_stufe(e: Einstellungen, monitore: Sequence[Monitor]) -> str | None:
    """Die größte Stufe, die der Spielmonitor ganz zeigt; None, wenn er unbekannt oder kleiner ist."""
    m = spielmonitor(e.monitor, monitore)
    if m is None:
        return None
    if m.breite < 1.5 * m.hoehe:
        return "original"
    return next((n for n in reversed(STUFEN) if n != "original" and _zeigt(m, n)), None)


def _zeigt(m: Monitor, name: str) -> bool:
    breite, hoehe = map(int, STUFEN[name][1].split("x"))
    return m.breite >= breite and m.hoehe >= hoehe


def zu_gross(e: Einstellungen, monitore: Sequence[Monitor]) -> Monitor | None:
    """Der Spielmonitor, wenn er weniger Bildpunkte hat als die gewählte Stufe, sonst None."""
    m, name = spielmonitor(e.monitor, monitore), stufe(e)
    return m if m and name not in (None, "original") and not _zeigt(m, name) else None


def zu_klein(e: Einstellungen, monitore: Sequence[Monitor]) -> Monitor | None:
    """Der Spielmonitor, wenn 1080p darauf im Vollbild vergrößert wird und WQHD passt, sonst None."""
    m = spielmonitor(e.monitor, monitore)
    passt = m is not None and m.breite >= 2560 and m.hoehe >= 1440
    return m if passt and e.vollbild and stufe(e) == "1080p" else None


# --- HD-Pakete und Spieldateien -------------------------------------------


@lru_cache(maxsize=128)
def _paket_faktor(datei: str, groesse: int, _zeit: int) -> int:
    """Prüft ein Paket und nennt seine Vergrößerung, 0 bei Schäden (Format: s3/play/src/hdpack.rs)."""
    try:
        with open(datei, "rb") as f:
            kopf = f.read(16)
            if len(kopf) < 16 or kopf[:8] not in (b"S3HD0001", b"S3HD0002"):
                return 0
            faktor = 2 if kopf[:8] == b"S3HD0001" else struct.unpack_from("<I", kopf, 12)[0]
            laenge = 40 * struct.unpack_from("<I", kopf, 8)[0]
            if 16 + laenge > groesse:
                return 0
            tabelle = f.read(laenge)
    except OSError:
        return 0
    if len(tabelle) != laenge:
        return 0
    for _, kleidung, art, b, h, start in struct.iter_unpack("<IIH10xHHQ8x", tabelle):
        # 0 und ab 0x80: Schatten, auch die weiteren Bilder eines bewegten Schattens.
        schatten = art & 255 == 0 or art & 255 >= 0x80
        je_punkt = 1 if schatten else 6 if kleidung else 4
        if start % 4 or start + b * h * je_punkt > groesse:
            return 0
    return faktor


@dataclass(frozen=True)
class HdPakete:
    ordner: Path
    fehlend: tuple[str, ...] = ()
    beschaedigt: tuple[str, ...] = ()
    # Vergrößerungen der brauchbaren Pakete; das Spiel nutzt nur Pakete mit dem eingestellten HD-Faktor.
    faktoren: tuple[int, ...] = (2,)

    @property
    def vollstaendig(self) -> bool:
        return not self.fehlend and not self.beschaedigt

    @property
    def text(self) -> str:
        if self.vollstaendig:
            return tr("Vollständig, {zahl} Pakete", zahl=len(HD_DATEIEN))
        teile = []
        if self.fehlend:
            teile.append(tr("es fehlen {pakete}", pakete=", ".join(self.fehlend)))
        if self.beschaedigt:
            teile.append(tr("beschädigt sind {pakete}", pakete=", ".join(self.beschaedigt)))
        return tr(
            "Unvollständig: {teile}. Dort erscheint die vergrößerte Originalgrafik.", teile="; ".join(teile)
        )


def hd_pruefen(ordner: Path) -> HdPakete | None:
    """None, wenn der Ordner kein brauchbares Paket enthält."""
    fehlend, beschaedigt, faktoren = [], [], set()
    for nummer in HD_DATEIEN:
        datei = ordner / f"{nummer}.s3hd"
        try:
            s = datei.stat()
        except OSError:
            fehlend.append(nummer)
            continue
        if faktor := _paket_faktor(str(datei), s.st_size, s.st_mtime_ns):
            faktoren.add(faktor)
        else:
            beschaedigt.append(nummer)
    if len(fehlend) + len(beschaedigt) == len(HD_DATEIEN):
        return None
    return HdPakete(ordner, tuple(fehlend), tuple(beschaedigt), tuple(sorted(faktoren)))


def hd_auswahl(orte: Sequence[Path]) -> list[Path]:
    """Alle Ordner mit Paketen: die Orte selbst und ihre direkten Unterordner."""
    gefunden = []
    for ort in orte:
        try:
            unterordner = sorted(o for o in ort.iterdir() if o.is_dir())
        except OSError:
            unterordner = []
        gefunden += [o for o in (ort, *unterordner) if hd_pruefen(o)]
    return list(dict.fromkeys(gefunden))


def hd_suchen(gespeichert: str, orte: Sequence[Path]) -> HdPakete | None:
    if gespeichert and (pakete := hd_pruefen(Path(gespeichert))):
        return pakete
    return next((p for p in map(hd_pruefen, hd_auswahl(orte)) if p), None)


def boden_pruefen(datei: Path) -> bool:
    """Prüft Kopf und Größe der Bodenkacheln (Format: s3/play/src/boden.rs)."""
    try:
        with open(datei, "rb") as f:
            return (
                f.read(8) == struct.pack("<II", BODEN_KANTE, BODEN_ARTEN)
                and os.fstat(f.fileno()).st_size == 8 + BODEN_ARTEN * BODEN_KANTE**2 * 4
            )
    except OSError:
        return False


def spielordner_gueltig(ordner: Path) -> bool:
    return (ordner / "S3.EXE").is_file()


def exe_bekannt(ordner: Path) -> bool:
    try:
        daten = (ordner / "S3.EXE").read_bytes()
    except OSError:
        return False
    return hashlib.sha256(daten).hexdigest() == EXE_SHA256


@dataclass(frozen=True)
class Lage:
    """Was auf der Platte vorhanden ist."""

    programm: bool = False
    spiel: Path | None = None
    exe_bekannt: bool = False
    hd: HdPakete | None = None
    hd_auswahl: tuple[Path, ...] = ()
    boden: Path | None = None

    @property
    def startbereit(self) -> bool:
        return self.programm and self.spiel is not None


def lage_pruefen(e: Einstellungen, p: Pfade) -> Lage:
    orte = [Path(e.spielordner)] if e.spielordner else []
    if p.spiel is not None:
        orte.append(p.spiel)
    spiel = next(filter(spielordner_gueltig, orte), None)
    return Lage(
        programm=p.skript.is_file() and _ausfuehrbar(p.programm),
        spiel=spiel,
        exe_bekannt=spiel is not None and exe_bekannt(spiel),
        hd=hd_suchen(e.hd_ordner, p.hd_orte),
        hd_auswahl=tuple(hd_auswahl(p.hd_orte)),
        boden=p.boden if boden_pruefen(p.boden) else None,
    )


# --- Startbefehl ---------------------------------------------------------


def wirksam(
    e: Einstellungen, hd_da: bool, monitore: Sequence[Monitor] = (), boden_da: bool = True
) -> Einstellungen:
    """Löst Kombinationen auf, die s3play ablehnt; die Auswahl selbst bleibt gespeichert."""
    e = replace(e, hd=e.hd and hd_da)
    if e.hd:
        skalierung = "pixelart" if e.skalierung == "integer" else e.skalierung
        e = replace(e, filter="none", skalierung=skalierung)
    elif e.skalierung == "integer":
        e = replace(e, filter="none")
    if e.hd_boden == "eigen" and not boden_da:
        e = replace(e, hd_boden="soft")
    if not monitor_angeschlossen(e.monitor, monitore):
        e = replace(e, monitor="largest")
    return e


def argumente(e: Einstellungen) -> list[str]:
    """Alle Optionen ausdrücklich, damit keine Vorgabe von s3play dazwischenkommt.

    Erwartet das Ergebnis von `wirksam`.
    """
    a = ["--resolution", "1280x720" if e.breitbild else "auto"]
    a += ["--filter", e.filter, "--scale", e.skalierung]
    a += ["--display", e.monitor, "--refresh", e.bildrate]
    if e.renderer != "auto":
        # Nur eine Abweichung von auto wird übergeben: Bei der Vorgabe bleiben Startbefehl und
        # HD-Kette unverändert, und ein älteres s3play würde die Option ablehnen.
        a += ["--renderer", e.renderer]
    if e.ausgabe != "auto":
        # Wie beim Renderer: nur die Abweichung, damit der Vorgabe-Startbefehl unverändert bleibt.
        a += ["--output", e.ausgabe]
    if not e.vollbild:
        a.append("--windowed")
    if e.spielstaende:
        a.append("--slot-names")
    if e.maus:
        a.append("--mouse-scroll")
    if e.tag_nacht:
        a.append("--day-night")
    if e.hd:
        a += ["--hd", "--hd-ground", e.hd_boden]
        if e.hd_faktor != "2":
            # Nur die Abweichung von der s3play-Vorgabe 2; ein älteres s3play ohne --hd-factor
            # bliebe bei der Vorgabe-Startweise unverändert nutzbar.
            a += ["--hd-factor", e.hd_faktor]
    return a


def _zusatz(hd_ordner: Path | None, boden: Path | None) -> dict[str, str]:
    if hd_ordner is None:
        return {}
    return {
        # Auch bei weichem und hartem Boden: Im Spiel lässt sich zwischen allen wechseln.
        **({"S3_HD_BODEN": str(boden)} if boden else {}),
        "S3_HD_DIR": str(hd_ordner),
        # Vulkan braucht für das Hochladen der doppelt großen Bilder deutlich länger.
        "SDL_RENDER_DRIVER": "opengl,vulkan,software",
    }


def _sprachwahl(e: Einstellungen) -> dict[str, str]:
    """Als Variable statt als Option --lang, die ein älteres s3play ablehnen würde."""
    return {} if e.sprache == "auto" else {"S3_LANG": e.sprache}


def umgebung(
    e: Einstellungen, hd_ordner: Path | None, basis: Mapping[str, str] | None = None,
    boden: Path | None = None,
) -> dict[str, str]:
    """Von S3_*/S4_* bleiben nur Schriftpfade, Programm und Sprache, der Rest könnte die Auswahl ändern."""
    basis = os.environ if basis is None else basis
    behalten = ("S4_FONT", "S4_BITMAP_FONT_DIR", "S3_LAUNCHER_PROGRAMM")
    env = {
        k: v
        for k, v in basis.items()
        if k in (*behalten, "S3_LANG") or not k.startswith(("S3_", "S4_"))
    }
    env.pop("LD_LIBRARY_PATH", None)
    # Das Spiel startet in einem anderen Ordner, relative Pfade gälten dort nicht.
    env.update({k: os.path.abspath(env[k]) for k in behalten if env.get(k)})
    env.update(_sprachwahl(e))
    env.update(_zusatz(hd_ordner if e.hd else None, boden))
    return env


def befehl(e: Einstellungen, p: Pfade, spiel: Path | None) -> list[str]:
    b = ["bash", str(p.skript), *argumente(e)]
    if spiel is not None:
        b.append(str(spiel))
    return b


def anzeige(pfad: Path) -> str:
    """Pfad für die Oberfläche, das Benutzerverzeichnis als $HOME."""
    home = str(Path.home())
    for h in dict.fromkeys((home, os.path.realpath(home))):
        if h != "/" and pfad.is_relative_to(h):
            return str(Path("$HOME") / pfad.relative_to(h))
    return str(pfad)


def _mit_home(text: str, home: str) -> str:
    """Quotet für die Shell und schreibt das Benutzerverzeichnis als $HOME."""
    for h in dict.fromkeys((home, os.path.realpath(home))):
        if h != "/" and (text == h or text.startswith(h + "/")):
            rest = re.sub(r'([\\"$`])', r"\\\1", text[len(h):])
            return f'"$HOME{rest}"'
    return shlex.quote(text)


# Variablen, die s3play etwas einschalten oder ändern, ohne dass eine Option es zurücknimmt.
STOERENDE_VARIABLEN = (
    "S3_HD", "S3_HD_TEXT", "S3_HD_CHECK", "S3_HD_FACTOR", "S3_SLOT_NAMES", "S3_MOUSE_SCROLL", "S3_WINDOWED", "S4_VSYNC",
    "S3_DAY_NIGHT", "S3_DAY_NIGHT_AT", "S4_RENDERER", "S4_OUTPUT", "S3_PRESET",
)


def befehl_text(
    e: Einstellungen, p: Pfade, spiel: Path | None, hd_ordner: Path | None,
    home: str | None = None, boden: Path | None = None,
) -> str:
    """Startbefehl zum Einfügen ins Terminal; dort gesetzte Variablen ändern die Auswahl nicht."""
    home = home or os.environ.get("HOME") or str(Path.home())
    ohne = ["env", *(teil for v in STOERENDE_VARIABLEN for teil in ("-u", v))]
    werte = {
        "S3_LAUNCHER_PROGRAMM": str(p.programm),
        **_sprachwahl(e),
        **_zusatz(hd_ordner if e.hd else None, boden),
    }
    zusatz = [f"{k}={_mit_home(v, home)}" for k, v in werte.items()]
    return " ".join(ohne + zusatz + [_mit_home(t, home) for t in befehl(e, p, spiel)])


# --- Protokoll -----------------------------------------------------------


def protokoll_kuerzen(
    datei: Path, grenze: int = PROTOKOLL_GRENZE, rest: int = PROTOKOLL_REST
) -> None:
    """Kürzt an Ort und Stelle, weil das laufende Spiel die Datei zum Anhängen offen hält."""
    try:
        with datei.open("r+b") as f:
            groesse = f.seek(0, os.SEEK_END)
            if groesse <= grenze:
                return
            f.seek(groesse - rest)
            ende = f.read().partition(b"\n")[2]
            f.seek(0)
            f.truncate()
            f.write(ende)
    except OSError:
        pass


_INTERNER_ABSTURZ = re.compile(
    r"^(the game stopped: |a jump to 0x[0-9a-f]+ found no owner"
    r"|das Spiel ist stehen geblieben: |ein Sprung nach 0x[0-9a-f]+ fand kein Ziel)", re.M
)


def absturz_im_protokoll(datei: Path) -> bool:
    """s3play fängt Fehler im Spielcode ab und endet dann trotzdem mit Code 0."""
    try:
        with datei.open("rb") as f:
            groesse = f.seek(0, os.SEEK_END)
            f.seek(max(0, groesse - 65536))
            text = f.read().decode("utf-8", "replace")
    except OSError:
        return False
    return bool(_INTERNER_ABSTURZ.search(text.rpartition(STARTMARKE)[2]))


# --- Spiel starten und überwachen ----------------------------------------


class SpielLaeuft(Exception):
    pass


def _sperren(datei: Path) -> int | None:
    """Offener Deskriptor mit Sperre, None wenn ein Spiel sie hält."""
    datei.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(datei, os.O_RDWR | os.O_CREAT | os.O_CLOEXEC, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError as fehler:
        os.close(fd)
        if fehler.errno in (errno.EWOULDBLOCK, errno.EACCES):
            return None
        raise
    return fd


def _programm_laeuft(programm: Path) -> bool:
    """Findet auch Spiele, die ein Terminal gestartet hat."""
    ziel = os.path.realpath(programm)
    for pid in filter(str.isdigit, os.listdir("/proc")):
        try:
            if os.readlink(f"/proc/{pid}/exe").removesuffix(" (deleted)") != ziel:
                continue
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                teile = f.read().split(b"\0")
        except OSError:
            continue
        if b"list" not in teile:
            return True
    return False


def spiel_laeuft(p: Pfade) -> bool:
    try:
        fd = _sperren(p.sperre)
    except OSError:
        return _programm_laeuft(p.programm)
    if fd is None:
        return True
    os.close(fd)
    return _programm_laeuft(p.programm)


@dataclass
class Lauf:
    prozess: subprocess.Popen
    protokoll: Path
    hd: bool
    mit_protokoll: bool = True
    code: int | None = field(default=None)

    def warten(self) -> int:
        self.code = self.prozess.wait()
        return self.code

    @property
    def abgestuerzt(self) -> bool:
        if self.code != 0:
            return True
        return self.mit_protokoll and absturz_im_protokoll(self.protokoll)


def starten(e: Einstellungen, p: Pfade, lage: Lage) -> Lauf:
    """Startet das Spiel in eigener Sitzung.

    Das Spiel erbt die Sperre. Sie gilt so bis zu seinem Ende, auch wenn der
    Launcher vorher beendet wird.
    """
    fd = _sperren(p.sperre)
    if fd is None:
        raise SpielLaeuft
    try:
        if _programm_laeuft(p.programm):
            raise SpielLaeuft
        b = befehl(e, p, lage.spiel)
        hd_ordner = lage.hd.ordner if lage.hd else None
        ausgabe, mit_protokoll = subprocess.DEVNULL, False
        try:
            p.protokoll.parent.mkdir(parents=True, exist_ok=True)
            protokoll_kuerzen(p.protokoll)
            ausgabe = p.protokoll.open("ab")
            zeile = befehl_text(e, p, lage.spiel, hd_ordner, boden=lage.boden)
            ausgabe.write(f"\n{STARTMARKE}{zeile}\n".encode())
            ausgabe.flush()
            mit_protokoll = True
        except OSError:
            pass
        try:
            prozess = subprocess.Popen(
                b,
                cwd=p.skript.parent,
                env={
                    **umgebung(e, hd_ordner, boden=lage.boden),
                    "S3_LAUNCHER_PROGRAMM": str(p.programm),
                },
                stdin=subprocess.DEVNULL,
                stdout=ausgabe,
                stderr=subprocess.STDOUT,
                start_new_session=True,
                pass_fds=(fd,),
            )
        finally:
            if ausgabe is not subprocess.DEVNULL:
                ausgabe.close()
        return Lauf(prozess, p.protokoll, e.hd, mit_protokoll)
    finally:
        os.close(fd)
