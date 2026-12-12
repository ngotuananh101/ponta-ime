#!/usr/bin/env python3
"""Bound canonical lowercase NFC spellings for the reviewed M4 grammar.

This deliberately overcounts accepted candidates. It is an evidence tool,
not a corpus generator or an oracle for any engine test.
"""

import hashlib
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1] / "crates/ponta-core/src"
CHECKED = {"p", "t", "c", "ch"}
ROW = re.compile(
    r'(?:Rime \{\s*scope: (?:OnsetScope::)?(\w+),\s*\.\.)?'
    r'(rime|glide)\(\s*"([^"\n]+)",\s*(OPEN_VELAR|VELAR|OPEN|&\[[^\]]+\]),'
    r'\s*(\d)(?:,\s*(true|false))?,?\s*\)(?:\s*\})?,'
)


def reviewed_source(path, sha256):
    data = (ROOT / path).read_bytes()
    if hashlib.sha256(data).hexdigest() != sha256:
        raise SystemExit(f"{path}: grammar changed; review the upper-bound proof")
    return data.decode("utf-8")


def allowed(onset, vowels, medial, scope):
    if not {
        "Any": True,
        "InitialOrQu": onset in {"", "q"},
        "QuOnly": onset == "q",
        "Consonant": onset not in {"", "q"},
        "Gi": onset == "gi",
    }[scope]:
        return False
    first = vowels[0]
    if onset == "q" and (medial or first in "uư" or first == "i" and vowels != "i"):
        return False
    front = first in "eêiy"
    return {
        "c": not front and not medial,
        "ng": not front,
        "g": not front or first == "i",
        "k": front,
        "gh": first in "eêi",
        "ngh": first in "eêi",
        "gi": first != "i",
    }.get(onset, True)


def main():
    reviewed_source(
        "orthography.rs", "c061eed14f39ab8d2b0474e071535338ef02402b3cd93ed3f6e87782ab6d3216"
    )
    # Alignment restricts onset/coda combinations beyond `allowed` below,
    # which the bound deliberately does not apply. Removing uô+p from the
    # rime table itself reduces the priced paths. Hosts and tone weights stay.
    source = reviewed_source(
        "orthography/tables.rs", "89b1c73310ccc973a9112f4056f98a50cbf43682241eb44528b5496af0e6f526"
    )
    onsets = re.findall(r'"([^"\n]*)"', source.split("ONSETS: &[&str] = &[", 1)[1].split("];", 1)[0])
    onsets += ["gi", "q"]  # Ordinary g + i already covers gi without a following vowel.
    body = source.split("const RIMES: &[Rime] = &[", 1)[1].split("];", 1)[0]
    body = re.sub(r"//[^\n]*", "", body)
    rows = list(ROW.finditer(body))
    if ROW.sub("", body).strip() or len(rows) != 58 or len(onsets) != 28:
        raise SystemExit("unexpected inventory syntax or size")

    named_codas = {
        name: re.findall(r'"([^"\n]*)"', expression)
        for name, expression in re.findall(r'const (\w+): &\[&str\] = &\[([^\]]+)\];', source)
    }
    checked, ordinary, split_open = 0, 0, 0
    qu_paths = 0
    for row in rows:
        scope, constructor, vowels, coda_expr, _, split = row.groups()
        codas = named_codas.get(coda_expr) or re.findall(r'"([^"\n]*)"', coda_expr)
        if not codas:
            raise SystemExit(f"could not read codas for {vowels!r}: {coda_expr}")
        for onset in onsets:
            if not allowed(onset, vowels, constructor == "glide", scope or "Any"):
                continue
            # Do not enforce medial/coda exceptions or deduplicate ambiguities.
            for coda in codas:
                # q is the onset *label* in allows_onset; the candidate
                # spells the reserved glide before the priced vowel sequence.
                prefix = "qu" if onset == "q" else onset
                spelling = prefix + vowels + coda
                qu_paths += int(spelling.startswith("qu"))
                if coda in CHECKED:
                    checked += 1
                elif not coda and split == "true":
                    split_open += 1
                else:
                    ordinary += 1
    ceiling = 2 * checked + 6 * ordinary + 11 * split_open
    if not qu_paths:
        raise SystemExit("reserved-u lane was not enumerated")
    print(f"rows={len(rows)} candidates={checked + ordinary + split_open} "
          f"checked={checked} ordinary={ordinary} split_open={split_open} "
          f"qu_paths={qu_paths} ceiling={ceiling}")


if __name__ == "__main__":
    main()
