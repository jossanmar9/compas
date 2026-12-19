#!/usr/bin/env python3
"""Genera els logotips de Compàs en SVG, amb el text convertit en traços (no cal tindre la lletra instal·lada).
Ús: python3 eines/logo/fes-marca.py carpeta-eixida
Necessita: pip install fonttools brotli uharfbuzz
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import io
import re
import sys
from pathlib import Path

import uharfbuzz as hb
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

AQUI = Path(__file__).resolve().parent
FONT = AQUI.parent / 'fonts' / 'public-sans.woff2'
TINTA, GRIS, BLANC = '#10233f', '#3d4e66', '#ffffff'
LEMA = {'ca': 'Gestió lliure per a associacions', 'es': 'Gestión libre para asociaciones'}


def instancia(pes: int):
    f = TTFont(FONT)
    f = instancer.instantiateVariableFont(f, {'wght': pes})
    f.flavor = None
    buf = io.BytesIO()
    f.save(buf)
    dades = buf.getvalue()
    return TTFont(io.BytesIO(dades)), hb.Font(hb.Face(dades))


NOM = instancia(800)
TEXT = instancia(500)


def text(cadena: str, mida: float, x: float, y: float, lletra, espai: float = 0.0):
    """Torna (path d, amplària) del text amb la línia de base a y"""
    ft, hbf = lletra
    upm = ft['head'].unitsPerEm
    buf = hb.Buffer()
    buf.add_str(cadena)
    buf.guess_segment_properties()
    hb.shape(hbf, buf, {'kern': True, 'liga': True})
    gs = ft.getGlyphSet()
    ordre = ft.getGlyphOrder()
    esc = mida / upm
    d, cx = [], 0.0
    for info, pos in zip(buf.glyph_infos, buf.glyph_positions):
        nom = ordre[info.codepoint]
        pen = SVGPathPen(gs)
        tp = TransformPen(pen, (esc, 0, 0, -esc, x + (cx + pos.x_offset) * esc, y - pos.y_offset * esc))
        gs[nom].draw(tp)
        d.append(pen.getCommands())
        cx += pos.x_advance + espai * upm
    return ' '.join(p for p in d if p), (cx - espai * upm) * esc


def simbol(x: float, y: float, mida: float, mono: str | None = None) -> str:
    """El símbol (simbol.svg) col·locat en (x, y) amb la mida donada"""
    s = (AQUI / 'simbol.svg').read_text()
    cos = re.search(r'<defs>.*</g>', s, re.S).group(0)
    if mono:
        cos = re.sub(r'fill="#[0-9a-f]{6}"(?=/>)', f'fill="{mono}"', cos)
    uid = f'talls{int(x)}{int(y)}{int(mida)}{mono or ""}'.replace('#', '')
    cos = cos.replace('id="talls"', f'id="{uid}"').replace('url(#talls)', f'url(#{uid})')
    return f'<g transform="translate({x:.1f} {y:.1f}) scale({mida / 100:.4f})">{cos}</g>'


def svg(amp: float, alt: float, cos: str, fons: str | None = None) -> str:
    rect = f'<rect width="{amp:.0f}" height="{alt:.0f}" fill="{fons}"/>' if fons else ''
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {amp:.0f} {alt:.0f}" width="{amp:.0f}" height="{alt:.0f}">\n'
            f'<!-- Compàs. Copyright (C) 2026 José Vicente Sanjuan. AGPL-3.0-or-later -->\n{rect}{cos}\n</svg>\n')


def horitzontal(lema: str | None, color: str, sub: str, mono: str | None = None, fons: str | None = None) -> str:
    m = 200  # mida del símbol
    nom, an = text('Compàs', 134 if lema else 150, m + 44, 124 if lema else 155, NOM, -0.035)
    cos = simbol(0, 0, m, mono) + f'<path d="{nom}" fill="{color}"/>'
    amp = m + 44 + an
    if lema:
        t, at = text(lema, 33, m + 48, 178, TEXT)
        cos += f'<path d="{t}" fill="{sub}"/>'
        amp = max(amp, m + 48 + at)
    return svg(amp + 12, m, cos, fons)


def vertical(lema: str | None, color: str, sub: str, mono: str | None = None, fons: str | None = None) -> str:
    amp = 900
    m = 420
    nom, an = text('Compàs', 190, 0, m + 220, NOM, -0.035)
    alt = m + 270
    cos = simbol((amp - m) / 2, 20, m, mono) + f'<g transform="translate({(amp - an) / 2:.1f} 0)"><path d="{nom}" fill="{color}"/></g>'
    if lema:
        t, at = text(lema, 52, 0, m + 300, TEXT)
        cos += f'<g transform="translate({(amp - at) / 2:.1f} 0)"><path d="{t}" fill="{sub}"/></g>'
        alt = m + 330
    return svg(amp, alt, cos, fons)


def main():
    eix = Path(sys.argv[1] if len(sys.argv) > 1 else 'marca')
    (eix / 'svg').mkdir(parents=True, exist_ok=True)
    w = lambda nom, s: (eix / 'svg' / nom).write_text(s)
    s = (AQUI / 'simbol.svg').read_text()
    w('compas-simbol.svg', s)
    w('compas-simbol-blanc.svg', svg(100, 100, simbol(0, 0, 100, BLANC)))
    w('compas-simbol-tinta.svg', svg(100, 100, simbol(0, 0, 100, TINTA)))
    for l in ('ca', 'es'):
        sufix = '' if l == 'ca' else '-es'
        for forma, f in (('horitzontal', horitzontal), ('vertical', vertical)):
            w(f'compas-{forma}-amb-lema{sufix}.svg', f(LEMA[l], TINTA, GRIS))
            w(f'compas-{forma}-amb-lema-negatiu{sufix}.svg', f(LEMA[l], BLANC, '#c9d4e2'))
    for forma, f in (('horitzontal', horitzontal), ('vertical', vertical)):
        w(f'compas-{forma}.svg', f(None, TINTA, GRIS))
        w(f'compas-{forma}-negatiu.svg', f(None, BLANC, BLANC))
        w(f'compas-{forma}-tinta.svg', f(None, TINTA, TINTA, TINTA))
        w(f'compas-{forma}-blanc.svg', f(None, BLANC, BLANC, BLANC))
    print('SVG fets a', eix / 'svg')


if __name__ == '__main__':
    main()
