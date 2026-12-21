#!/usr/bin/env python3
"""Revisió d'accessibilitat: obri l'app de desenvolupament amb les dades de prova, recorre les mateixes pantalles
que les captures dels manuals i passa axe-core (https://github.com/dequelabs/axe-core) per cada una.
Ús: python3 eines/revisa-accessibilitat.py camí/a/axe.min.js [ca|es]
     (axe.min.js: npm pack axe-core i descomprimir-lo; cal l'app de desenvolupament, com per a captures.py)
Escriu un resum per pantalla i torna 1 si hi ha errors greus o crítics, o si l'app no ha arribat a alguna pantalla
(així també serveix de prova de fum: l'app s'obri amb dades i es pot recórrer sencera).
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import json
import shutil
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import captures as c  # noqa: E402


def main():
    axe = Path(sys.argv[1]).resolve()
    idioma = sys.argv[2] if len(sys.argv) > 2 else 'ca'
    eixida = Path(tempfile.mkdtemp(prefix='compas-axe-')) / 'revisio.jsonl'
    entorn = dict(COMPAS_AXE=str(axe), COMPAS_AXE_EIXIDA=str(eixida))
    amb = lambda passos: [(n, r, (a or []) + ['espera:800', 'revisa']) for n, r, a in passos]  # noqa: E731
    # Primera pantalla (sense dades) i entrada
    buida = Path(tempfile.mkdtemp(prefix='compas-buida-'))
    c.executa(buida, amb([('configuracio', '', [])]), idioma, entra=False, entorn_extra=entorn)
    dades = c.entitat(idioma)
    c.executa(dades, amb([('entrada', '', [])]), idioma, entra=False, entorn_extra=entorn)
    banc = dades / 'extracte.n43'
    c.extracte_banc(dades / 'compas.db', banc)
    i = c.ids(dades / 'compas.db')
    vistes, passos = set(), []
    # A més de les pantalles dels manuals, les d'ajustos que hi falten
    extra = [('compte', 'compte', []), ('ajustos', 'ajustos', []), ('configuracio', 'configuracio', [])]
    for p in c.pla_manual(i, banc) + c.pla_web(i, banc) + extra:
        if p[1] not in vistes:
            vistes.add(p[1])
            passos.append(p)
    c.executa(dades, amb(passos), idioma, entorn_extra=entorn)
    shutil.rmtree(dades, ignore_errors=True)
    shutil.rmtree(buida, ignore_errors=True)

    esperades = len(passos) + 2
    regles = defaultdict(lambda: {'impacte': '', 'ajuda': '', 'pantalles': [], 'llocs': set()})
    pantalles = 0
    for linia in eixida.read_text().splitlines() if eixida.exists() else []:
        r = json.loads(linia)
        pantalles += 1
        for e in r['errors']:
            g = regles[e['id']]
            g['impacte'], g['ajuda'] = e['impacte'], e['ajuda']
            g['pantalles'].append(r['ruta'] or '#/')
            g['llocs'].update(e['llocs'])
    print(f'{pantalles} pantalles revisades de {esperades}')
    for id_, g in sorted(regles.items(), key=lambda x: ['critical', 'serious', 'moderate', 'minor'].index(x[1]['impacte'] or 'minor')):
        print(f"\n[{g['impacte']}] {id_}: {g['ajuda']}  ({len(g['pantalles'])} pantalles)")
        for l in sorted(g['llocs'])[:12]:
            print('   ', l)
    greus = [k for k, g in regles.items() if g['impacte'] in ('critical', 'serious')]
    falten = esperades - pantalles
    if falten > 0:
        print(f"\nL'app no ha arribat a {falten} de les {esperades} pantalles")
    sys.exit(1 if greus or falten > 0 else 0)


if __name__ == '__main__':
    main()
