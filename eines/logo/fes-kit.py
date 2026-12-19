#!/usr/bin/env python3
"""Genera tota la imatge corporativa de Compàs: logotips (SVG i PNG), icones, banners per a xarxes,
fotos de perfil, un cartell A4 i la guia de marca en PDF.
Ús: python3 eines/logo/fes-kit.py carpeta-eixida
Necessita: rsvg-convert, ImageMagick (convert), Google Chrome o Chromium, i pip install fonttools brotli uharfbuzz segno
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import shutil
import subprocess
import sys
from pathlib import Path

import segno

AQUI = Path(__file__).resolve().parent
ARREL = AQUI.parent.parent
WEB = 'https://jossanmar9.github.io/compas/'
COLORS = [('Blau', '#1d4f9c'), ('Verd', '#2e7d32'), ('Groc', '#e8a200'), ('Taronja', '#e9551f'), ('Roig', '#c41f30'), ('Lila', '#6a3d9a')]
TEXTOS = {
    'ca': {'titol': "Per a portar l'associació sense fulls de càlcul.", 'sub': 'Gratuït i sense núvol. Windows, Linux, macOS i Android.',
           'curt': 'Gestió lliure per a associacions', 'llista': 'Socis, quotes, banc, escola, activitats, caixa i junta, en l\'ordinador de l\'entitat.',
           'qr': 'Descarrega\'l gratis', 'web': 'jossanmar9.github.io/compas'},
    'es': {'titol': 'Para llevar la asociación sin hojas de cálculo.', 'sub': 'Gratuito y sin nube. Windows, Linux, macOS y Android.',
           'curt': 'Gestión libre para asociaciones', 'llista': 'Socios, cuotas, banco, escuela, actividades, caja y junta, en el ordenador de la entidad.',
           'qr': 'Descárgalo gratis', 'web': 'jossanmar9.github.io/compas/es'},
}
TIPUS = {'ca': ['Societats musicals', 'Clubs esportius', 'Colles i muixerangues', 'Associacions culturals', 'AMPA i AFA', 'Falles i fogueres', 'Comparses', 'Penyes', 'Federacions'],
         'es': ['Sociedades musicales', 'Clubes deportivos', 'Collas y muixerangues', 'Asociaciones culturales', 'AMPA y AFA', 'Fallas y hogueras', 'Comparsas', 'Peñas', 'Federaciones']}


def chrome() -> str:
    c = shutil.which('google-chrome') or shutil.which('chromium') or shutil.which('chromium-browser')
    if not c:
        sys.exit('Cal Google Chrome o Chromium')
    return c


def captura(html: Path, png: Path, amp: int, alt: int, transparent: bool = False):
    ordre = [chrome(), '--headless=new', '--no-sandbox', '--hide-scrollbars', '--allow-file-access-from-files', '--virtual-time-budget=3000',
             f'--window-size={amp},{alt}', f'--screenshot={png}', html.as_uri()]
    if transparent:
        ordre.insert(4, '--default-background-color=00000000')
    subprocess.run(ordre, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def pdf(html: Path, eixida: Path):
    subprocess.run([chrome(), '--headless=new', '--no-sandbox', '--allow-file-access-from-files', '--virtual-time-budget=3000',
                    '--no-pdf-header-footer', f'--print-to-pdf={eixida}', html.as_uri()], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def cap(extra: str = '') -> str:
    fonts = (ARREL / 'eines' / 'fonts').as_uri()
    return f'''<!doctype html><meta charset="utf-8"><style>
@font-face{{font-family:P;src:url({fonts}/public-sans.woff2);font-weight:300 900}}
@font-face{{font-family:A;src:url({fonts}/atkinson-hyperlegible-regular.woff)}}
@font-face{{font-family:A;src:url({fonts}/atkinson-hyperlegible-bold.woff);font-weight:700}}
*{{box-sizing:border-box}}h1{{text-wrap:balance}}html,body{{margin:0}}body{{font-family:P,sans-serif;color:#10233f;background:#fff}}
.barra{{display:flex;gap:.3em}}.barra i{{width:1.6em;height:.38em;border-radius:.2em}}
.pant{{border:2px solid #b9c4d2;border-radius:10px;padding:8px;background:#fff}}.pant img{{display:block;width:100%;border-radius:4px}}
{extra}</style>'''


def barra() -> str:
    return '<div class="barra">' + ''.join(f'<i style="background:{c}"></i>' for _, c in COLORS) + '</div>'


def main():
    eix = Path(sys.argv[1] if len(sys.argv) > 1 else 'marca').resolve()
    if eix.exists():
        shutil.rmtree(eix)
    subprocess.run([sys.executable, str(AQUI / 'fes-marca.py'), str(eix / 'logotips')], check=True, stdout=subprocess.DEVNULL)
    svg = eix / 'logotips' / 'svg'
    tmp = eix / '.html'
    tmp.mkdir()

    # Logotips en PNG
    png = eix / 'logotips' / 'png'
    png.mkdir()
    for f in sorted(svg.glob('*.svg')):
        alt = 1024 if 'simbol' in f.name else (600 if 'horitzontal' in f.name else 1200)
        subprocess.run(['rsvg-convert', '-h', str(alt), str(f), '-o', str(png / f.with_suffix('.png').name)], check=True)

    # Icones
    ic = eix / 'icones'
    ic.mkdir()
    for m in (16, 32, 48, 64, 128, 180, 192, 256, 512, 1024):
        subprocess.run(['rsvg-convert', '-w', str(m), '-h', str(m), str(AQUI / 'simbol.svg'), '-o', str(ic / f'compas-{m}.png')], check=True)
    subprocess.run(['convert', *[str(ic / f'compas-{m}.png') for m in (16, 32, 48, 64, 128, 256)], str(ic / 'favicon.ico')], check=True)

    # Fotos de perfil (xarxes, WhatsApp, YouTube...): el símbol amb marge perquè no el retalle el cercle
    perfil = eix / 'xarxes'
    perfil.mkdir()
    s = (svg / 'compas-simbol.svg').as_uri()
    for nom, fons in (('perfil', '#ffffff'), ('perfil-fosc', '#10233f')):
        h = tmp / f'{nom}.html'
        h.write_text(cap() + f'<div style="width:800px;height:800px;background:{fons};display:grid;place-items:center"><img src="{s}" width="480"></div>')
        captura(h, perfil / f'{nom}-800x800.png', 800, 800)

    # Banners
    def banner(nom, amp, alt, l, cos, extra=''):
        h = tmp / f'{nom}-{l}.html'
        h.write_text(cap(extra) + f'<div style="width:{amp}px;height:{alt}px;overflow:hidden;position:relative">{cos}</div>')
        captura(h, perfil / f'{nom}-{l}-{amp}x{alt}.png', amp, alt)

    for l, t in TEXTOS.items():
        logo_h = (svg / ('compas-horitzontal-amb-lema.svg' if l == 'ca' else 'compas-horitzontal-amb-lema-es.svg')).as_uri()
        logo_hn = (svg / 'compas-horitzontal.svg').as_uri()
        pant = (ARREL / 'docs' / 'imatges' / l / 'web-club-inici.webp').as_uri()
        xips = ''.join(f'<li><i style="background:{COLORS[i % 6][1]}"></i>{n}</li>' for i, n in enumerate(TIPUS[l]))
        estil_xips = 'ul.x{list-style:none;padding:0;margin:0;display:flex;flex-wrap:wrap;gap:12px}ul.x li{display:flex;align-items:center;gap:10px;font-weight:650;border:2px solid #dfe5ec;border-radius:99px;padding:.35em .8em .35em .5em}ul.x li i{width:.8em;height:.8em;border-radius:50%}'
        # Ample amb captura: README de GitHub, vista prèvia del repositori, compartir l'enllaç
        for nom, amp, alt, esq, mt in (('banner-readme', 1600, 800, 690, 104), ('github-social', 1280, 640, 560, 86), ('compartir', 1200, 630, 540, 80)):
            banner(nom, amp, alt, l, f'''<div style="display:grid;grid-template-columns:{esq}px 1fr;height:100%">
<div style="padding:{alt * .1:.0f}px 0 0 {amp * .05:.0f}px"><img src="{logo_hn}" style="height:{mt}px">
<h1 style="font-size:{mt * .62:.0f}px;line-height:1.05;letter-spacing:-.035em;font-weight:800;margin:{alt * .08:.0f}px 0 {alt * .04:.0f}px;max-width:{esq - 60}px">{t['titol']}</h1>
<p style="font:{mt * .27:.0f}px/1.4 A;color:#3d4e66;margin:0 0 {alt * .05:.0f}px;max-width:{esq - 80}px">{t['sub']}</p><div style="font-size:{mt * .3:.0f}px">{barra()}</div></div>
<div style="background:#f3f6fa;display:flex;align-items:center;padding-left:{amp * .035:.0f}px"><div class="pant" style="width:{amp * .7:.0f}px"><img src="{pant}"></div></div></div>''')
        # Capçaleres estretes: X/Twitter i LinkedIn (sense res important a les vores, que les xarxes retallen)
        for nom, amp, alt in (('capcalera-x', 1500, 500), ('capcalera-linkedin', 1584, 396)):
            banner(nom, amp, alt, l, f'''<div style="display:grid;grid-template-columns:{amp * .5:.0f}px 1fr;grid-template-rows:{alt}px;align-items:center">
<div style="padding-left:{amp * .06:.0f}px"><h1 style="font-size:{alt * (.1 if 'linkedin' in nom else .12):.0f}px;line-height:1.08;letter-spacing:-.035em;font-weight:800;margin:0 0 {alt * .06:.0f}px">{t['titol']}</h1>
<div style="font-size:{alt * .05:.0f}px">{barra()}</div></div>
<div style="background:#f3f6fa;height:{alt}px;overflow:hidden;padding-left:40px"><div class="pant" style="width:{amp * .55:.0f}px;margin-top:{alt * .35:.0f}px"><img src="{pant}"></div></div></div>''')
        # Portada de Facebook (es veu retallada en el mòbil: tot al centre)
        banner('portada-facebook', 1640, 624, l, f'''<div style="height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;background:#fff">
<img src="{logo_h}" style="height:150px"><p style="font:34px/1.4 A;color:#3d4e66;margin:40px 0 34px">{t['llista']}</p><div style="font-size:30px">{barra()}</div></div>''')
        # YouTube: la zona que es veu en tots els aparells és el centre (1546x423)
        banner('banner-youtube', 2560, 1440, l, f'''<div style="height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;background:#fff">
<img src="{logo_h}" style="height:230px"><div style="font-size:40px;margin-top:46px">{barra()}</div></div>''')
        # Publicació quadrada (Instagram, Facebook, WhatsApp)
        banner('publicacio', 1080, 1080, l, f'''<div style="height:100%;display:flex;flex-direction:column;background:#fff">
<div style="padding:84px 84px 0"><img src="{logo_hn}" style="height:96px"><h1 style="font-size:74px;line-height:1.04;letter-spacing:-.04em;font-weight:800;margin:56px 0 28px">{t['titol']}</h1>
<ul class="x" style="font-size:25px">{xips}</ul></div>
<div style="flex:1;background:#f3f6fa;margin-top:56px;padding:56px 0 0 84px;overflow:hidden"><div class="pant" style="width:1200px"><img src="{pant}"></div></div></div>''', estil_xips)

        # Cartell A4 per al tauler d'anuncis, amb QR a la web
        qr = tmp / f'qr-{l}.svg'
        segno.make(WEB + ('es/' if l == 'es' else ''), error='m').save(str(qr), scale=10, border=0, dark='#10233f')
        cartell = eix / 'impresos'
        cartell.mkdir(exist_ok=True)
        h = tmp / f'cartell-{l}.html'
        h.write_text(cap('@page{size:A4;margin:0}' + estil_xips) + f'''<div style="width:210mm;height:296mm;padding:20mm 20mm 18mm;display:flex;flex-direction:column;overflow:hidden">
<img src="{logo_h}" style="height:30mm;align-self:flex-start"><h1 style="font-size:40pt;line-height:1.05;letter-spacing:-.035em;font-weight:800;margin:20mm 0 8mm">{t['titol']}</h1>
<p style="font:15pt/1.45 A;color:#3d4e66;margin:0 0 9mm">{t['llista']} {t['sub']}</p><ul class="x" style="font-size:12pt;gap:3mm">{xips}</ul>
<div class="pant" style="margin:10mm 0 0;height:82mm;overflow:hidden"><img src="{pant}"></div>
<div style="margin-top:auto;display:flex;align-items:center;gap:9mm"><img src="{qr.as_uri()}" style="width:34mm;height:34mm">
<div><b style="font-size:20pt">{t['qr']}</b><p style="font:14pt A;margin:2mm 0 4mm;color:#3d4e66">{t['web']}</p><div style="font-size:14pt">{barra()}</div></div></div></div>''')
        pdf(h, cartell / f'cartell-A4-{l}.pdf')

    # Guia de marca
    mostres = ''.join(f'<div class="m"><i style="background:{c}"></i><b>{n}</b><span>{c}</span></div>' for n, c in COLORS + [('Tinta', '#10233f'), ('Gris', '#3d4e66'), ('Fons', '#f3f6fa')])
    u = lambda n: (svg / n).as_uri()
    h = tmp / 'guia.html'
    h.write_text(cap('''@page{size:A4;margin:16mm}body{font:11pt/1.5 A}h1{font:800 30pt P;letter-spacing:-.03em;margin:0 0 4mm}h2{font:750 16pt P;margin:9mm 0 3mm;letter-spacing:-.02em}
p{margin:0 0 3mm;max-width:160mm}.g{display:grid;grid-template-columns:1fr 1fr;gap:5mm}.c{border:1px solid #e1e6ed;border-radius:6px;padding:7mm;display:grid;place-items:center;min-height:42mm}
.c img{max-width:100%;max-height:30mm}.f{background:#10233f;border-color:#10233f}.peu{font-size:9pt;color:#56657a}
.mm{display:grid;grid-template-columns:repeat(3,1fr);gap:4mm}.m{display:flex;align-items:center;gap:3mm}.m i{width:12mm;height:12mm;border-radius:3px;border:1px solid #e1e6ed}.m b{display:block}.m span{color:#56657a;font-size:9pt;margin-left:auto}
.no{display:grid;grid-template-columns:repeat(4,1fr);gap:4mm;font-size:9pt;color:#56657a}.no div{border:1px solid #e1e6ed;border-radius:6px;padding:4mm;text-align:center}.no img{height:14mm;margin:0 auto 2mm;display:block}''') + f'''
<img src="{u('compas-horitzontal-amb-lema.svg')}" style="height:22mm"><h1 style="margin-top:10mm">Guia de marca</h1>
<p>Compàs és un programa lliure per a portar associacions de tota mena. El símbol són sis peces de colors que fan un hexàgon: entitats diferents dins d'un mateix programa.</p>
<h2>Logotips</h2><p>Hi ha versió horitzontal i vertical, amb el lema i sense. Sobre fons fosc, la versió en negatiu. Quan l'espai és molt menut (icona, foto de perfil), només el símbol.</p>
<div class="g"><div class="c"><img src="{u('compas-horitzontal-amb-lema.svg')}"></div><div class="c f"><img src="{u('compas-horitzontal-amb-lema-negatiu.svg')}"></div>
<div class="c"><img src="{u('compas-vertical.svg')}"></div><div class="c"><img src="{u('compas-simbol.svg')}" style="max-height:26mm"></div></div>
<h2>Espai lliure i mida mínima</h2><p>Deixa al voltant del logotip, com a mínim, l'amplària d'una peça del símbol. El logotip horitzontal no ha de fer menys de 30 mm (120 px) d'ample; el símbol, menys de 16 px.</p>
<h2>Colors</h2><div class="mm">{mostres}</div>
<p style="margin-top:4mm">Els sis colors identifiquen els tipus d'entitat i van sempre junts en el símbol. Per a textos i fons, la tinta blava i el blanc.</p>
<h2>Lletra</h2><p><b style="font:800 14pt P">Public Sans</b> per al nom i els títols, i <b>Atkinson Hyperlegible</b> per al text, que es llig bé també amb poca vista. Les dues són lliures (SIL Open Font License).</p>
<h2>Què no cal fer</h2><div class="no"><div><img src="{u('compas-simbol.svg')}" style="transform:scaleX(1.5)">No deformar-lo</div><div><img src="{u('compas-simbol.svg')}" style="filter:hue-rotate(120deg)">No canviar els colors</div>
<div><img src="{u('compas-simbol.svg')}" style="transform:rotate(30deg)">No girar-lo</div><div style="background:#e8a200"><img src="{u('compas-simbol.svg')}">No posar-lo sobre colors forts</div></div>
<p class="peu" style="margin-top:8mm">Compàs. Copyright © 2026 José Vicente Sanjuan. Els logotips es distribuïxen amb el programa, sota la llicència AGPL-3.0-or-later. Fitxers originals: eines/logo al repositori.</p>''')
    pdf(h, eix / 'guia-de-marca.pdf')

    (eix / 'LLEGIU.txt').write_text('''Imatge corporativa de Compàs

logotips/svg   Logotips en vectorial (per a imprimir o ampliar sense perdre qualitat)
logotips/png   Els mateixos en PNG amb fons transparent
  compas-simbol             només el símbol (icones, fotos de perfil)
  compas-horitzontal        símbol i nom en una línia (capçaleres, documents)
  compas-vertical           símbol damunt del nom (cartells, portades)
  ...-amb-lema              amb «Gestió lliure per a associacions» (-es: en castellà)
  ...-negatiu               per a fons fosc
  ...-tinta / ...-blanc     d'un sol color (segells, gravats, fotocòpies)
icones         El símbol en PNG de 16 a 1024 px i favicon.ico
xarxes         Foto de perfil, capçaleres de X i LinkedIn, portada de Facebook, banner de YouTube,
               publicació quadrada, vista prèvia de GitHub, banner del README i imatge per a compartir l'enllaç (ca i es)
impresos       Cartell A4 amb codi QR a la web (ca i es)
guia-de-marca.pdf   Com fer servir el logotip, els colors i les lletres
''')
    shutil.rmtree(tmp)
    print('Imatge corporativa feta a', eix)


if __name__ == '__main__':
    main()
