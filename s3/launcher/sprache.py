"""Sprache der Oberfläche: Deutsch, sonst Englisch.

Die deutschen Texte stehen im Programm, `tr` schlägt die englischen in englisch.py nach.
"""

from __future__ import annotations

import locale
import os
import re
from typing import Mapping

from englisch import TEXTE

SPRACHEN = ("auto", "de", "en")
# Umgebung beim Start, weil `einstellen` LANGUAGE ändert.
_SYSTEM = dict(os.environ)
_gewaehlt = "de"


def aus_umgebung(env: Mapping[str, str]) -> str:
    """S3_LANG, sonst die Sprache des Systems.

    Deutsch gilt für Deutsch und wenn nichts eingestellt ist, sonst Englisch.
    Gleiche Regeln wie in s3/play/src/lang.rs.
    """
    if (fest := env.get("S3_LANG", "").strip().lower()) in ("de", "en"):
        return fest

    def kurz(name: str) -> str:
        return re.split(r"[_.@]", name, maxsplit=1)[0].lower()

    gebiet = next(filter(None, map(env.get, ("LC_ALL", "LC_MESSAGES", "LANG"))), "")
    if kurz(gebiet) in ("", "c", "posix"):
        return "de"
    liste = [*env.get("LANGUAGE", "").split(":"), gebiet]
    return next((s for s in map(kurz, liste) if s in ("de", "en")), "en")


def einstellen(wahl: str = "auto") -> str:
    """Legt die Sprache fest und gibt sie zurück.

    LANGUAGE stellt auch die eigenen Texte von GTK um, etwa Fensterknöpfe und deren
    Namen für Screenreader.
    """
    global _gewaehlt
    _gewaehlt = wahl if wahl in ("de", "en") else aus_umgebung(_SYSTEM)
    os.environ["LANGUAGE"] = _gewaehlt
    try:
        # Erst danach beachtet gettext das geänderte LANGUAGE.
        locale.setlocale(locale.LC_MESSAGES, "")
    except locale.Error:
        pass
    return _gewaehlt


def aktuell() -> str:
    return _gewaehlt


def merken(text: str) -> str:
    """Kennzeichnet einen Text, den erst `tr` bei der Anzeige übersetzt."""
    return text


def tr(text: str, **werte) -> str:
    """Der Text in der eingestellten Sprache, mit eingesetzten Werten."""
    if _gewaehlt == "en":
        text = TEXTE.get(text, text)
    return text.format(**werte) if werte else text
