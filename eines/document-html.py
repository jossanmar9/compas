#!/usr/bin/env python3
"""Converteix un manual o guia (Markdown) en una pàgina HTML preparada per a imprimir en PDF.
Ús: python3 eines/document-html.py docs/manual-usuari.md eixida.html
Després: navegador sense interfície (Chrome/Edge) --print-to-pdf (ho fa eines/pdf.sh)
Cal Pillow (pip install pillow) per a passar les captures WebP a JPEG: sense, el PDF ocupa el triple.
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import base64
import io
import os
import re
import sys
from pathlib import Path

ARREL = Path(__file__).resolve().parent.parent
A = re.ASCII  # les expressions de la versió anterior (PHP) entenien \w i \s com a ASCII


def h(v) -> str:
    """Com htmlspecialchars(ENT_QUOTES) de PHP"""
    return str(v if v is not None else '').replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;').replace('"', '&quot;').replace("'", '&#039;')


def en_linia(s: str) -> str:
    s = h(s)
    s = re.sub(r'`([^`]+)`', r'<code>\1</code>', s)
    s = re.sub(r'\*\*([^*]+)\*\*', r'<strong>\1</strong>', s)
    s = re.sub(r'(?<![\w*])\*([^*]+)\*(?!\w)', r'<em>\1</em>', s, flags=A)
    return re.sub(r'\[([^\]]+)\]\((https?:[^)\s]+|#[\w-]+)\)', r'<a href="\2">\1</a>', s, flags=A)


def markdown(md: str, imatge=None) -> str:
    """Conversor senzill de Markdown a HTML: títols, paràgrafs, llistes, taules, codi, cites i captures.
    imatge(ruta) torna l'URL que s'ha d'usar per a una imatge, o None si no existeix."""
    html, llista, para, codi, taula = [], None, [], False, False

    def tanca():
        nonlocal llista, para
        if para:
            html.append('<p>' + ' '.join(para) + '</p>')
            para = []
        if llista:
            html.append(f'</{llista}>')
            llista = None

    for linia in re.split(r'\r\n|\n|\r', md):
        if linia.startswith('```'):
            tanca()
            html.append('</pre>' if codi else '<pre>')
            codi = not codi
            continue
        if codi:
            html.append(h(linia) + '\n')
            continue
        if linia.strip().startswith('|'):
            if re.match(r'^[\s|:-]+$', linia, A):
                continue  # separador de capçalera
            cel = [c.strip() for c in linia.strip().strip('|').split('|')]
            if not taula:
                tanca()
                html.append('<div class="taula-wrap"><table class="taula"><thead><tr><th>' + '</th><th>'.join(map(en_linia, cel)) + '</th></tr></thead><tbody>')
                taula = True
            else:
                # Les caselles de marca (✔ o —) van centrades, com en una taula de permisos
                html.append('<tr>' + ''.join(
                    f'<td class="permis{" no" if c == "—" else ""}">{c}</td>' if c in ('✔', '—') else f'<td>{en_linia(c)}</td>' for c in cel) + '</tr>')
            continue
        if taula:
            html.append('</tbody></table></div>')
            taula = False
        m = re.match(r'^!\[([^\]]*)\]\(([\w/.-]+)\)\s*$', linia.strip(), A)
        if m:
            tanca()
            src = imatge(m.group(2)) if imatge else m.group(2)
            if src:
                html.append(f'<figure class="captura"><img src="{h(src)}" alt="{h(m.group(1))}" loading="lazy">'
                            + (f'<figcaption>{en_linia(m.group(1))}</figcaption>' if m.group(1) else '') + '</figure>')
            continue
        if linia.strip() == '':
            tanca()
            continue
        m = re.match(r'^(#{1,4})\s+(.*)$', linia, A)
        if m:
            tanca()
            n = len(m.group(1)) + 1
            ident = re.sub(r'[\W_]+', '-', m.group(2).lower()).strip('-')
            html.append(f'<h{n} id="{h(ident)}">{en_linia(m.group(2))}</h{n}>')
            continue
        m = re.match(r'^\s*([-*]|\d+\.)\s+(.*)$', linia, A)
        if m:
            if para:
                html.append('<p>' + ' '.join(para) + '</p>')
                para = []
            tipus = 'ol' if m.group(1)[0].isdigit() else 'ul'
            if llista != tipus:
                if llista:
                    html.append(f'</{llista}>')
                inici = int(m.group(1)[:-1]) if tipus == 'ol' else 0
                html.append(f'<ol start="{inici}">' if tipus == 'ol' and inici > 1 else f'<{tipus}>')
                llista = tipus
            html.append('<li>' + en_linia(m.group(2)) + '</li>')
            continue
        if linia.startswith('> '):
            tanca()
            html.append('<blockquote>' + en_linia(linia[2:]) + '</blockquote>')
            continue
        if llista:
            html.append(f'</{llista}>')
            llista = None
        para.append(en_linia(linia.strip()))
    tanca()
    return ''.join(html) + ('</tbody></table></div>' if taula else '')


def main():
    if len(sys.argv) < 3:
        sys.exit('Ús: python3 eines/document-html.py entrada.md eixida.html')
    entrada = Path(sys.argv[1])
    md = entrada.read_text()
    m = re.search(r'^# (.+)$', md, re.M)
    titol = m.group(1).strip() if m else 'Compàs'
    docs = entrada.resolve().parent
    try:
        from PIL import Image
    except ImportError:
        Image = None
        print('Avís: sense Pillow, les captures van en WebP i el PDF serà més gran', file=sys.stderr)

    def imatge(ruta: str):
        f = docs / ruta
        if not re.match(r'^imatges/(ca|es)/[\w-]+\.(jpg|png|webp)$', ruta, A) or not f.is_file():
            print(f'Falta la imatge {ruta}', file=sys.stderr)
            return None
        # Les captures són WebP; Chrome les guardaria al PDF sense comprimir (i el manual passaria de 12 a 40 MB): es passen a JPEG
        if f.suffix == '.webp' and Image:
            b = io.BytesIO()
            Image.open(f).convert('RGB').save(b, 'JPEG', quality=78)
            return 'data:image/jpeg;base64,' + base64.b64encode(b.getvalue()).decode()
        tipus = {'.png': 'png', '.webp': 'webp'}.get(f.suffix, 'jpeg')
        return f'data:image/{tipus};base64,' + base64.b64encode(f.read_bytes()).decode()

    cos = markdown(re.sub(r'^# .*(\r\n|\n|\r)', '', md, count=1, flags=re.M), imatge)
    castella = bool(re.search(r'usuario|instalacion|administracion|\.es\.md$', entrada.name))
    lema = 'Gestión libre para asociaciones' if castella else 'Gestió lliure per a associacions'
    v = os.environ.get('COMPAS_VERSIO')
    if not v:
        mv = re.search(r'^version = "([^"]+)"', (ARREL / 'rust' / 'Cargo.toml').read_text(), re.M)
        v = mv.group(1) if mv else ''
    versio = ('Versión ' if castella else 'Versió ') + v
    logo = 'data:image/png;base64,' + base64.b64encode((ARREL / 'docs' / 'imatges' / 'logo-compas.png').read_bytes()).decode()
    # En imprimir no hi ha desplaçament: les imatges no poden tindre càrrega diferida
    cos = cos.replace(' loading="lazy"', '')
    # Les tecles (<kbd>) dels manuals
    cos = cos.replace('&lt;kbd&gt;', '<kbd>').replace('&lt;/kbd&gt;', '</kbd>')
    estil = (Path(__file__).resolve().parent / 'document.css').read_text()
    html = f'''<!doctype html>
<html lang="{'es' if castella else 'ca-valencia'}">
<head>
<meta charset="utf-8">
<title>{h(titol)}</title>
<style>
{estil}</style>
</head>
<body>
<section class="portada">
  <img src="{logo}" alt="Compàs">
  <h1>{h(titol)}</h1>
  <p>{h(lema)}</p>
  <p class="versio">{h(versio)}</p>
  <p class="autor">José Vicente Sanjuan</p>
</section>
<main>{cos}</main>
</body>
</html>'''
    Path(sys.argv[2]).write_text(html)


if __name__ == '__main__':
    main()
