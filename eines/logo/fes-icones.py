#!/usr/bin/env python3
"""Les icones de l'app, fetes com el logotip: peces planes separades per un tall, i una peça del color de la secció.
Ix rust/ui/src/lib/icones.ts (el que fa servir l'app) i, si es dona una carpeta, un SVG per icona i una làmina per a revisar-les.
Ús: python3 eines/logo/fes-icones.py [carpeta-eixida]
Necessita: pip install shapely (i cairosvg per a la làmina)
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import math
import sys
from pathlib import Path

from shapely import affinity
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import unary_union

AQUI = Path(__file__).resolve().parent
ARREL = AQUI.parent.parent
G = 1.5  # el tall entre peces, en una quadrícula de 24

# Els colors del logotip i un to més clar per a damunt del menú fosc
COLORS = {
    'blau': ('#1d4f9c', '#7aa5ec'), 'verd': ('#2e7d32', '#6cc070'), 'groc': ('#e8a200', '#f3bd3a'),
    'taronja': ('#e9551f', '#f5814f'), 'roig': ('#c41f30', '#f06373'), 'lila': ('#6a3d9a', '#b18ae0'),
}
ORDRE = ['blau', 'verd', 'groc', 'taronja', 'roig', 'lila']


# ---------- Peces bàsiques ----------
def R(x, y, w, h, r=1.2):
    """Rectangle amb les cantonades arredonides."""
    return box(x + r, y + r, x + w - r, y + h - r).buffer(r, quad_segs=8)


def C(cx, cy, r):
    return Point(cx, cy).buffer(r, quad_segs=16)


def P(*pts, r=0.0):
    p = Polygon(pts)
    return p.buffer(-r).buffer(r, quad_segs=8) if r else p


def L(*pts, w=1.6, cap=1):
    """Una línia gruixuda (per a buidar o per a peces primes)."""
    return LineString(pts).buffer(w / 2, cap_style=cap, quad_segs=8)


def arc(cx, cy, r, a0, a1, w):
    """Un tros d'anell, d'a0 a a1 graus (0 = dreta, en sentit horari en pantalla)."""
    n = 40
    ext = [(cx + (r + w / 2) * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + (r + w / 2) * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]
    inn = [(cx + (r - w / 2) * math.cos(math.radians(a1 - (a1 - a0) * i / n)), cy + (r - w / 2) * math.sin(math.radians(a1 - (a1 - a0) * i / n))) for i in range(n + 1)]
    return Polygon(ext + inn)


def sector(cx, cy, r, a0, a1):
    n = 40
    return Polygon([(cx, cy)] + [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)])


def persona(cx, top, cap=3.4, cos=7.0, baix=21.5):
    """Cap i cos: el cos és la part de dalt d'un cercle."""
    c = C(cx, top + cap, cap)
    ytors = top + 2 * cap + 1.6
    tors = C(cx, ytors + cos, cos).intersection(box(0, ytors, 24, baix))
    return c, tors


def hex_(cx, cy, r, rot=90):
    return Polygon([(cx + r * math.cos(math.radians(rot + 60 * i)), cy + r * math.sin(math.radians(rot + 60 * i))) for i in range(6)]).buffer(-0.5).buffer(0.5, quad_segs=6)


def sense(a, *b):
    """a menys b, amb el tall entre peces."""
    return a.difference(unary_union(b).buffer(G, quad_segs=8))


def F(main, accent=None):
    return {'m': main, 'a': accent}


# ---------- El logotip: sis peces en hexàgon ----------
def peces_logo(escala=24 / 100):
    pts = [
        [(50, 6), (11.89, 28), (37.01, 42.5), (50, 35)], [(11.89, 28), (11.89, 72), (37.01, 57.5), (37.01, 42.5)],
        [(11.89, 72), (50, 94), (50, 65), (37.01, 57.5)], [(50, 94), (88.11, 72), (62.99, 57.5), (50, 65)],
        [(88.11, 72), (88.11, 28), (62.99, 42.5), (62.99, 57.5)], [(88.11, 28), (50, 6), (50, 35), (62.99, 42.5)],
    ]
    talls = unary_union([LineString(l).buffer(1.15 * 100 / 24 / 2 * 1.2, cap_style=3) for l in [
        [(50, 35), (50, 6)], [(37.01, 42.5), (11.89, 28)], [(37.01, 57.5), (11.89, 72)], [(50, 65), (50, 94)], [(62.99, 57.5), (88.11, 72)], [(62.99, 42.5), (88.11, 28)]]])
    peces = []
    for p in pts:
        g = Polygon(p).difference(talls)
        g = affinity.scale(g, escala, escala, origin=(0, 0))
        g = affinity.scale(g, 1.12, 1.12, origin=(12, 12))  # que òmpliga la quadrícula com les altres
        peces.append(g)
    return peces


# ---------- Les icones ----------
def icones():
    I = {}

    # Persones (blau)
    c1, t1 = persona(9, 4.2)
    c2, t2 = persona(16.6, 3.2, cap=3.0, cos=6.2, baix=19.5)
    I['persones'] = F(unary_union([c1, t1]), sense(unary_union([c2, t2]), c1, t1))
    carnet = R(11.5, 12, 11, 8.5, 1.3).difference(unary_union([L((14, 15.2), (20, 15.2), w=1.4), L((14, 17.8), (18, 17.8), w=1.4)]))
    c, t = persona(8, 3.5, cap=3.4, cos=6.6, baix=20.5)
    I['socis'] = F(sense(unary_union([c, t]), carnet), carnet)
    c, t = persona(12, 2.5, cap=4.0, cos=8.0, baix=21.5)
    I['compte'] = F(t, c)

    # Escola (verd)
    esq = P((2, 5.5), (11.2, 7), (11.2, 20.5), (2, 19), r=0.6)
    dre = P((12.8, 7), (22, 5.5), (22, 19), (12.8, 20.5), r=0.6)
    I['alumnes'] = F(esq, dre)
    pis = R(9, 2.5, 13, 9.5, 1.2)
    c, t = persona(7.5, 8.2, cap=3.0, cos=6.3, baix=21.5)
    I['professors'] = F(unary_union([c, t]), sense(pis, c, t))
    I['grups'] = F(unary_union([C(7.2, 16, 4.6), C(16.8, 16, 4.6)]).difference(C(12, 7.6, 4.6).buffer(G)), C(12, 7.6, 4.6))
    I['horari'] = F(sense(C(12, 12, 10), sector(12, 12, 10, -90, 0)).difference(L((12, 12.5), (7.2, 15.5), w=1.8)), sector(12, 12, 10, -90, 0))
    full = R(4, 2, 14, 20, 1.4)
    check = L((12.6, 16.5), (15.4, 19.3), (21, 13), w=2.6, cap=1)
    I['notes'] = F(sense(full, check).difference(unary_union([L((7.5, 7), (14.5, 7), w=1.6), L((7.5, 11), (14.5, 11), w=1.6)])), check)
    seg = unary_union([C(16.5, 15, 4.3), P((13.6, 17.5), (12.3, 23), (14.9, 21.6), (16.3, 22.9), (16.6, 18.8)), P((19.4, 17.5), (20.7, 23), (18.1, 21.6), (16.7, 22.9), (16.4, 18.8))])
    I['butlletins'] = F(sense(R(3, 2, 14, 19, 1.4), seg).difference(unary_union([L((6.5, 6.5), (13.5, 6.5), w=1.6), L((6.5, 10.3), (13.5, 10.3), w=1.6)])), seg)

    # Agrupacions (groc)
    cm, tm = persona(12, 4.5, cap=3.4, cos=7.0, baix=22)
    ce, te = persona(5.2, 3.5, cap=2.7, cos=5.4, baix=18)
    cd, td = persona(18.8, 3.5, cap=2.7, cos=5.4, baix=18)
    centre = unary_union([cm, tm])
    I['agrupacions'] = F(sense(unary_union([ce, te, cd, td]), centre), centre)
    hx = hex_(17.5, 16.5, 5.2)
    c, t = persona(9, 2.8, cap=3.6, cos=7.2, baix=21.5)
    I['membres'] = F(sense(unary_union([c, t]), hx), hx)
    darrere = R(8, 2, 13, 16, 1.3)
    davant = R(3, 6, 13, 16, 1.3).difference(unary_union([L((6.3, 11), (12.7, 11), w=1.6), L((6.3, 14.5), (12.7, 14.5), w=1.6), L((6.3, 18), (10.5, 18), w=1.6)]))
    I['repertori'] = F(davant, sense(darrere, R(3, 6, 13, 16, 1.3)))
    # Inventari: una prestatgeria amb caixes (en el menú posa «Inventari» per a totes les entitats)
    moble = unary_union([R(2, 1.8, 2.4, 20.4, 0.8), R(19.6, 1.8, 2.4, 20.4, 0.8), R(2, 10.2, 20, 2.2, 0.6), R(2, 19.8, 20, 2.4, 0.8)])
    caixa_a = R(6, 13.2 + G - 0.6, 7.2, 6.6 - G + 0.6, 0.8)
    caixes = unary_union([R(6, 3.6, 5.2, 6.6 - G + 0.6 + 0.4, 0.8), R(12.6, 5.8, 5.2, 4.4 - G + 0.6 + 0.4, 0.8), R(14.6, 15.2, 3.4, 4.6 - G + 0.6, 0.6)])
    I['instruments'] = F(unary_union([moble, caixes.difference(moble.buffer(G))]), caixa_a.difference(moble.buffer(G)))
    fletxa = unary_union([L((12.5, 13), (19, 13), w=2.4, cap=2), P((17.5, 8.5), (23, 13), (17.5, 17.5))])
    cx_ = R(2, 5, 13, 15, 1.4).difference(L((5.5, 9.5), (11.5, 9.5), w=1.8))
    I['cessions'] = F(sense(cx_, fletxa), fletxa)
    cos_ = P((7.2, 3), (16.8, 3), (16.8, 21.5), (7.2, 21.5), r=0.8).difference(C(12, 2.4, 2.6))
    maniga = unary_union([P((7.2, 3), (1.5, 6.5), (3.5, 11.5), (7.2, 10), r=0.5), P((16.8, 3), (22.5, 6.5), (20.5, 11.5), (16.8, 10), r=0.5)])
    I['uniformes'] = F(sense(cos_, maniga), maniga)

    # Economia (taronja)
    I['resum_economic'] = F(unary_union([R(3, 12, 5, 9, 1), R(16, 9, 5, 12, 1)]), R(9.5, 3, 5, 18, 1))
    pts = [(4, 2), (18, 2), (18, 22)]
    for i in range(1, 6):
        pts.append((18 - i * 14 / 6, 20.3 if i % 2 else 22))
    pts.append((4, 22))
    rebut = P(*pts, r=0.7)
    moneda = C(17.5, 16.5, 5.2)
    I['rebuts'] = F(sense(rebut, moneda).difference(unary_union([L((7.5, 6.5), (14.5, 6.5), w=1.6), L((7.5, 10.3), (12, 10.3), w=1.6)])),
                    moneda.difference(C(17.5, 16.5, 2.3)))
    teulada = P((12, 1.8), (22.5, 8), (1.5, 8), r=0.6)
    I['remeses'] = F(unary_union([R(3.5, 10, 3.6, 8, 0.6), R(10.2, 10, 3.6, 8, 0.6), R(16.9, 10, 3.6, 8, 0.6), R(2, 19.5, 20, 3, 0.8)]), teulada)
    a1 = unary_union([arc(12, 12, 8, 200, 340, 2.6), P((18.4, 4.2), (21.9, 10.6), (15.1, 10.0))])
    a2 = unary_union([arc(12, 12, 8, 20, 160, 2.6), P((5.6, 19.8), (2.1, 13.4), (8.9, 14.0))])
    I['mandats'] = F(a2, a1)
    caixa2 = R(2, 9, 20, 13, 1.6).difference(L((8, 14), (16, 14), w=1.8))
    moneda2 = C(12, 5.2, 4.2).intersection(box(0, 0, 24, 7.8))
    I['caixa'] = F(caixa2, moneda2)
    I['pressupost'] = F(sense(C(11, 13, 9), sector(11, 13, 9, -90, 0)), affinity.translate(sector(11, 13, 9, -90, 0), 2.0, -1.4))
    tiquet = P((2, 6), (22, 6), (22, 18), (2, 18)).difference(unary_union([C(2, 12, 2.2), C(22, 12, 2.2)])).buffer(-0.4).buffer(0.4)
    tall = box(15.3, 0, 15.3 + G, 24)
    trosA = tiquet.intersection(box(0, 0, 15.3, 24))
    trosB = tiquet.intersection(box(15.3 + G, 0, 24, 24))
    I['loteries'] = F(trosA.difference(unary_union([L((6, 10), (11.5, 10), w=1.6), L((6, 14), (9.5, 14), w=1.6)])), trosB)
    m1 = R(3, 17, 13, 4.2, 2.1)
    m2 = R(4.5, 11.5, 13, 4.2, 2.1)
    m3 = R(3, 6, 13, 4.2, 2.1)
    mes = unary_union([L((19.5, 2.5), (19.5, 9.5), w=2.4, cap=2), L((16, 6), (23, 6), w=2.4, cap=2)])
    I['subvencions'] = F(sense(unary_union([m1.difference(m2.buffer(G)), m2.difference(m3.buffer(G)), m3]), mes), mes)

    # Entitat (roig)
    cap_ = R(2.5, 4, 19, 6, 1.4)
    cos2 = R(2.5, 4, 19, 18, 1.4).difference(box(0, 0, 24, 10 + G))
    graella = unary_union([R(x, y, 3, 2.6, 0.5) for x in (6, 10.5, 15) for y in (13.5, 17.5)])
    I['activitats'] = F(cos2.difference(graella), cap_)
    con = P((2.5, 9), (8, 9), (16, 4), (16, 20), (8, 15), (2.5, 15), r=0.8)
    mane = P((4.5, 15), (8, 15), (9, 21), (6, 21), r=0.6)
    ones = unary_union([arc(14, 12, 5.8, -45, 45, 1.8), arc(14, 12, 9.0, -45, 45, 1.8)]).difference(box(0, 0, 17.7, 24))
    I['comunicats'] = F(unary_union([con, sense(mane, con)]), ones)
    taula = R(1.5, 14.5, 21, 3.2, 1)
    caps = unary_union([C(5, 9.5, 2.7), C(12, 8, 2.9), C(19, 9.5, 2.7)])
    potes = unary_union([R(4, 17.7 + G, 2.4, 4.3 - G + 0.3, 0.6), R(17.6, 17.7 + G, 2.4, 4.3 - G + 0.3, 0.6)])
    I['junta'] = F(unary_union([caps, potes]), taula)
    b1 = unary_union([R(2, 3, 13, 10, 2.5), P((5, 12), (5, 16.5), (9.5, 12))])
    b2 = unary_union([R(9, 9, 13, 10, 2.5), P((19, 18), (19, 22.5), (14.5, 18))])
    I['reunions'] = F(sense(b1, b2), b2)
    carpeta = unary_union([P((2, 4), (9, 4), (11, 6.5), (22, 6.5), (22, 20), (2, 20), r=1.2)])
    sola = P((2, 10), (22, 10), (22, 20), (2, 20), r=1.2)
    I['documents'] = F(sola, sense(carpeta, sola))
    targeta = R(1.5, 4.5, 21, 15, 1.8)
    foto = R(4.5, 8, 6, 8, 1)
    I['llicencies'] = F(targeta.difference(foto.buffer(G)).difference(unary_union([L((13.5, 10), (19, 10), w=1.6), L((13.5, 14), (17.5, 14), w=1.6)])), foto)
    h1, h2, h3 = hex_(12, 6.2, 4.6), hex_(6.4, 16.2, 4.6), hex_(17.6, 16.2, 4.6)
    I['entitats_federades'] = F(unary_union([h2, h3]), h1)
    medalla = C(12, 8.5, 6.2)
    cintes = unary_union([P((8, 12), (5.5, 22), (8.7, 20.3), (10.6, 22.5), (12, 14)), P((16, 12), (18.5, 22), (15.3, 20.3), (13.4, 22.5), (12, 14))])
    I['carrecs_festa'] = F(sense(cintes, medalla), medalla.difference(C(12, 8.5, 2.4)))

    # Documents i dades (lila)
    pics = unary_union([R(2.5, y, 3.6, 3.6, 0.8) for y in (4.2, 10.2, 16.2)])
    barres = unary_union([R(8.5, y + 0.4, 13, 2.8, 1.0) for y in (4.2, 10.2, 16.2)])
    I['llistats'] = F(barres, pics)
    safata = P((2, 13), (6, 13), (8, 16.5), (16, 16.5), (18, 13), (22, 13), (22, 21.5), (2, 21.5), r=1.2)
    baixa = unary_union([L((12, 1.5), (12, 8.5), w=2.6, cap=2), P((7, 7.5), (17, 7.5), (12, 13))])
    I['importa'] = F(safata, baixa)

    # Llistes i opcions, i l'app
    barres = unary_union([L((3, y), (21, y), w=2.0, cap=1) for y in (6, 12, 18)])
    poms = unary_union([C(8, 6, 2.9), C(16, 12, 2.9), C(10, 18, 2.9)])
    I['ajustos'] = F(sense(barres, poms), poms)
    I['cerca'] = F(C(10, 10, 7.2).difference(C(10, 10, 4.6)), L((15.6, 15.6), (21, 21), w=3.4, cap=1).difference(C(10, 10, 7.2).buffer(G)))
    preg = unary_union([arc(12, 9, 3.6, 180, 405, 2.4), L((12 + 3.6 * math.cos(math.radians(45)), 9 + 3.6 * math.sin(math.radians(45))), (12, 13.4), (12, 14.2), w=2.4, cap=1)])
    I['ajuda'] = F(C(12, 12, 10.5).difference(preg.buffer(0.1)).difference(C(12, 17.4, 1.5)), None)
    porta = P((3, 2.5), (14, 2.5), (14, 21.5), (3, 21.5), r=1.2)
    surt = unary_union([L((10, 12), (17, 12), w=2.4, cap=2), P((16, 7), (22, 12), (16, 17))])
    I['ix'] = F(sense(porta, surt), surt)
    I['menu'] = F(unary_union([R(2.5, 4, 19, 3, 1.5), R(2.5, 17, 19, 3, 1.5)]), R(2.5, 10.5, 19, 3, 1.5))
    I['arrere'] = F(unary_union([L((20, 12), (8, 12), w=2.6, cap=2), P((10, 5), (3, 12), (10, 19))]), None)
    I['nou'] = F(unary_union([L((12, 4), (12, 20), w=3, cap=1), L((4, 12), (20, 12), w=3, cap=1)]), None)
    return I


# ---------- Eixida ----------
def d_(g) -> str:
    """Una geometria (amb forats) com a camí SVG."""
    if g is None or g.is_empty:
        return ''
    gs = getattr(g, 'geoms', [g])
    out = []
    for p in gs:
        if p.geom_type != 'Polygon' or p.area < 0.05:
            continue
        p = p.simplify(0.04)
        for anell in [p.exterior, *p.interiors]:
            c = list(anell.coords)[:-1]
            out.append('M' + ' '.join(f'{x:.2f} {y:.2f}'.replace('.00', '') for x, y in c) + 'Z')
    return ''.join(out)


# Quina secció (color) té cada icona
SECCIO = {}
for noms, color in [
    ('persones socis compte', 'blau'), ('alumnes professors grups horari notes butlletins', 'verd'),
    ('agrupacions membres repertori instruments cessions uniformes', 'groc'),
    ('resum_economic rebuts remeses mandats caixa pressupost loteries subvencions', 'taronja'),
    ('activitats comunicats junta reunions documents llicencies entitats_federades carrecs_festa', 'roig'),
    ('llistats importa', 'lila'),
]:
    for n in noms.split():
        SECCIO[n] = color


def main():
    I = icones()
    peces = peces_logo()
    ts = ['// Fet per eines/logo/fes-icones.py: no ho toques a mà. Quadrícula de 24; m = peces en el color del text, a = la peça de color.',
          '// SPDX-License-Identifier: AGPL-3.0-or-later', '',
          'export const ICONES: Record<string, { m: string; a?: string }> = {']
    for nom, f in I.items():
        a = d_(f['a'])
        ts.append(f"  {nom}: {{ m: '{d_(f['m'])}'" + (f", a: '{a}'" if a else '') + ' },')
    ts += ['};', '', "// Les sis peces del logotip, en l'ordre dels colors: blau, verd, groc, taronja, roig i lila",
           'export const PECES: string[] = [', *[f"  '{d_(p)}'," for p in peces], '];', '']
    dest = ARREL / 'rust' / 'ui' / 'src' / 'lib' / 'icones.ts'
    dest.write_text('\n'.join(ts), encoding='utf-8')
    print('Fet:', dest.relative_to(ARREL), f'({len(I)} icones)')

    if len(sys.argv) < 2:
        return
    eix = Path(sys.argv[1]).resolve()
    (eix / 'svg').mkdir(parents=True, exist_ok=True)
    for nom, f in I.items():
        col = COLORS[SECCIO.get(nom, 'blau')][0] if nom in SECCIO else '#10233f'
        a = d_(f['a'])
        (eix / 'svg' / f'{nom}.svg').write_text(
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="{d_(f["m"])}" fill="#10233f" fill-rule="evenodd"/>'
            + (f'<path d="{a}" fill="{col}" fill-rule="evenodd"/>' if a else '') + '</svg>\n', encoding='utf-8')
    (eix / 'svg' / 'inici.svg').write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">'
        + ''.join(f'<path d="{d_(p)}" fill="{COLORS[ORDRE[i]][0]}"/>' for i, p in enumerate(peces)) + '</svg>\n', encoding='utf-8')
    print('SVG a', eix / 'svg')


if __name__ == '__main__':
    main()
