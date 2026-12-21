#!/usr/bin/env python3
"""Genera la web de presentació de Compàs (GitHub Pages) en valencià i castellà.
Ús: python3 eines/web.py carpeta-eixida
Els textos són a eines/web-textos.json. Copia el logotip, unes quantes captures (docs/imatges) i les tipografies.
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import datetime
import json
import os
import re
import shutil
import sys
from pathlib import Path

ARREL = Path(__file__).resolve().parent.parent
EINES = ARREL / 'eines'
# Si es canvia el compte de GitHub, només cal canviar estes línies
REPO = 'https://github.com/jossanmar9/compas'
CORREU = 'compas.lliure@gmail.com'
FORMULARI = 'https://forms.gle/qFcmkXbef3sCvywT8'  # el formulari de contacte (Google Forms)
WEB = 'https://jossanmar9.github.io/compas/'  # adreça pública (per a la imatge que es veu en compartir l'enllaç)
# Captures de la galeria (eines/captures.py web, amb les entitats grans inventades de eines/dades-prova)
CAPTURES = ['web-inici', 'web-persona', 'web-socis', 'web-alumne', 'web-horari', 'web-notes', 'web-agrupacio', 'web-repertori', 'web-economia',
            'web-rebuts', 'web-remesa', 'web-banc', 'web-pressupost', 'web-loteria', 'web-junta', 'web-llistat', 'web-copies',
            'web-club-inici', 'web-club', 'web-club-equip', 'web-activitat', 'web-club-socis', 'web-club-horari',
            'web-falla', 'web-falla-carrecs', 'web-falla-socis', 'web-falla-loteria', 'web-falla-activitat', 'web-falla-economia']


def versio_programa() -> str:
    if os.environ.get('COMPAS_VERSIO'):
        return os.environ['COMPAS_VERSIO']
    m = re.search(r'^version = "([^"]+)"', (ARREL / 'rust' / 'Cargo.toml').read_text(), re.M)
    return m.group(1) if m else ''


def e(s) -> str:
    """Com htmlspecialchars(ENT_QUOTES) de PHP"""
    return str(s).replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;').replace('"', '&quot;').replace("'", '&#039;')


PLANTILLA = """<!doctype html>
<html lang="{t[lang]}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{t[titol]}</title>
<meta name="description" content="{t[descripcio]}">
<meta property="og:title" content="{t[titol]}">
<meta property="og:description" content="{t[descripcio]}">
<meta property="og:type" content="website">
<meta property="og:url" content="{urlPagina}">
<meta property="og:image" content="{compartir}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:locale" content="{t[og_locale]}">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#ffffff">
<link rel="icon" href="{base}img/simbol.ico">
<link rel="canonical" href="{urlPagina}">
<link rel="alternate" hreflang="ca" href="{web}">
<link rel="alternate" hreflang="es" href="{web}es/">
<link rel="alternate" hreflang="x-default" href="{web}">
<link rel="preload" href="{base}fonts/atkinson-hyperlegible-regular.woff" as="font" type="font/woff" crossorigin>
<link rel="preload" href="{base}fonts/bricolage-grotesque.woff" as="font" type="font/woff" crossorigin>
<link rel="stylesheet" href="{base}estil.css">
</head>
<body>
<a class="salta" href="#principal">{t[salta]}</a>
<header class="cap-web"><div class="barra">
  <a class="marca" href="./"><img src="{base}img/simbol.png" alt="" width="64" height="64"><span>Compàs</span></a>
  <nav aria-label="{t[nav_menu]}">
    <a href="#entitats">{t[nav_tipus]}</a>
    <a href="#filosofia">{t[nav_filo]}</a>
    <a href="#que">{t[nav_que]}</a>
    <a href="#captures">{t[nav_veure]}</a>
    <a href="#preguntes">{t[nav_faq]}</a>
    <a class="idioma" href="{t[altre_url]}" hreflang="{t[altre]}" lang="{t[altre]}">{t[altre_nom]}</a>
    <a class="nav-baixa" href="#comencar">{t[download]}</a>
  </nav>
</div></header>

<main id="principal">
<section class="hero">
  <div class="hero-text">
    <h1>{t[hero]}</h1>
    <p class="entrada">{t[hero_text]}</p>
    <div class="accions">
      <a class="boto" href="#comencar">{t[download]}</a>
      <a class="boto secundari" href="#captures">{t[demo]}</a>
    </div>
    <p class="versio">{versioHero}</p>
  </div>
  <ul class="suro">{suro}</ul>
</section>

<section id="entitats" class="entitats" aria-labelledby="entitats-titol">
  <div class="dins">
    <h2 id="entitats-titol">{t[tipus_frase]}</h2>
    <ul class="tipus-entitats">{tipus}</ul>
    <p class="peu-entitats">{t[tipus_peu]}</p>
  </div>
</section>

<section class="seccio any" aria-labelledby="any-titol">
  <h2 id="any-titol">{t[any_titol]}</h2>
  <ol class="mesos">{mesos}</ol>
</section>

<section id="filosofia" class="historia-sec" aria-labelledby="filo-titol">
  <div class="dins"><div class="carta paper">{pin6}
    <div class="historia-cap">
      <h2 id="filo-titol">{t[filo_titol]}</h2>
      <p class="signa">{t[qui_signa]}</p>
    </div>
    <div class="historia">
      {qui}
      <h3>{t[filo_fets]}</h3>
      <ul class="fets">{filo}</ul>
      <p class="contacte">{contacte}</p>
      <p><a href="{repo}">{t[filo_codi]}</a></p>
    </div>
  </div></div>
</section>

<section id="que" class="seccio">
  <div class="cap">
    <h2>{t[que_titol]}</h2>
    <p>{t[que_intro]}</p>
  </div>
  <div class="arees">{arees}</div>
  <details class="totes-funcions"><summary>{t[all]}</summary><dl class="moduls">{moduls}</dl></details>
</section>

<section id="captures" class="seccio galeria">
  <div class="cap">
    <h2>{t[veure_titol]}</h2>
    <p>{t[veure_intro]}</p>
  </div>
  <div class="pestanyes" role="tablist" aria-label="{t[galeries_nom]}">{pestanyes}</div>
  <figure class="principal">
    <div class="visor"><span class="cinta cinta-e" aria-hidden="true"></span><span class="cinta cinta-d" aria-hidden="true"></span>
      <img id="captura" src="{base}img/{l}/{primera}.webp" alt="{peu_primera}">
      <button type="button" class="fletxa ant" aria-label="{t[anterior]}">‹</button>
      <button type="button" class="fletxa seg" aria-label="{t[seguent]}">›</button>
    </div>
    <figcaption id="peu" aria-live="polite">{peu_primera}</figcaption>
  </figure>
  {miniatures}
</section>

<section id="comencar" class="descarregues">
  <div class="dins">
    <div class="cartell paper">{pin1}
      <div class="cap"><h2>{t[com_titol]}</h2><p>{t[free]} {t[retalla]}.</p></div>
      <div class="paquets">{downloads}</div>
    </div>
    <p class="nota">{versioText} <a href="{descarrega}">{t[latest]}</a></p>
    <details class="ajuda"><summary>{t[help]}</summary><ol class="passos">{passos}</ol><p><a href="{guia}">{t[avis_mes]}</a></p><ul class="punts">{req}</ul></details>
    <h3>{t[docs_titol]}</h3><ul class="docs">{docs}</ul>
  </div>
</section>

<section id="preguntes" class="seccio preguntes">
  <div class="cap">
    <h2>{t[faq_titol]}</h2>
    <p>{t[faq_intro]}</p>
  </div>
  <div class="faq paper">{pin3}{faq}</div>
  <details class="ajuda"><summary>{t[accounts]}</summary><h3 class="comp-titol">{t[comptes_titol]}</h3>
  <p class="comptes-intro">{t[comptes_intro]}</p>
  <div class="taula-comp-wrap"><table class="taula-comp taula-comptes"><thead><tr>{comptesCap}</tr></thead><tbody>{comptes}</tbody></table></div></details>
</section>
</main>

<aside class="baixa-fixa" aria-label="{t[download]}" hidden><a class="boto" href="#comencar">{t[download]}</a></aside>

<footer class="peu">
  <div class="peu-dins">
    <p class="peu-marca"><img src="{base}img/simbol.png" alt="" width="40" height="40"> <span><b>Compàs</b> {t[fi]}</span></p>
    <p>{t[lliure]} {t[ia]}</p>
    <ul class="peu-enllacos">
      <li><a href="{repo}">{t[codi]}</a></li>
      <li><a href="{repo}/blob/main/CHANGELOG.md">{t[novetats]}</a></li>
      <li><a href="{repo}/blob/main/LICENSE">AGPL-3.0-or-later</a></li>
      <li><a href="{repo}/blob/main/LLICENCIA.md">{t[llicencia]}</a></li>
      <li><a href="{repo}/blob/main/PRIVACITAT.md">{t[privacitat]}</a></li>
      <li><a href="mailto:{correu}">{correu}</a></li>
    </ul>
    <p class="peu-resp">© {any} José Vicente Sanjuan. {t[resp]}</p>
  </div>
</footer>

<script>
// Mòbil: el botó de descàrrega es queda a baix quan els botons de dalt ja no es veuen
(() => {{
  const fixa = document.querySelector('.baixa-fixa');
  const dalt = document.querySelector('.hero .accions');
  if (!fixa || !dalt || !('IntersectionObserver' in window)) return;
  fixa.hidden = false;
  new IntersectionObserver(([e]) => fixa.classList.toggle('visible', !e.isIntersecting && e.boundingClientRect.top < 0)).observe(dalt);
}})();
(() => {{
  const img = document.getElementById('captura');
  const pestanyes = [...document.querySelectorAll('.pestanyes [role="tab"]')];
  let botons = [...document.querySelector('.panell-galeria:not([hidden])').querySelectorAll('button')];
  let actual = 0;
  const mostra = i => {{
    actual = (i + botons.length) % botons.length;
    const b = botons[actual];
    img.src = b.dataset.src; img.alt = b.dataset.peu;
    document.getElementById('peu').textContent = b.dataset.peu;
    botons.forEach(x => x.removeAttribute('aria-current'));
    b.setAttribute('aria-current', 'true');
    const llista = b.closest('.miniatures');
    llista.scrollLeft = b.parentElement.offsetLeft - llista.offsetLeft;
  }};
  document.querySelectorAll('.miniatures').forEach(llista => llista.querySelectorAll('button').forEach((b, i) => b.addEventListener('click', () => mostra(i))));
  // Pestanyes: canvien les miniatures i mostren la primera captura del tipus d'entitat
  const tria = (p, focus) => {{
    pestanyes.forEach(x => {{
      const sel = x === p;
      x.setAttribute('aria-selected', sel ? 'true' : 'false');
      x.tabIndex = sel ? 0 : -1;
      document.getElementById(x.getAttribute('aria-controls')).hidden = !sel;
    }});
    botons = [...document.getElementById(p.getAttribute('aria-controls')).querySelectorAll('button')];
    mostra(0);
    if (focus) p.focus();
  }};
  pestanyes.forEach((p, i) => {{
    p.addEventListener('click', () => tria(p));
    p.addEventListener('keydown', e => {{
      if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
      e.preventDefault(); e.stopPropagation();
      tria(pestanyes[(i + (e.key === 'ArrowRight' ? 1 : -1) + pestanyes.length) % pestanyes.length], true);
    }});
  }});
  document.querySelector('.fletxa.ant').addEventListener('click', () => mostra(actual - 1));
  document.querySelector('.fletxa.seg').addEventListener('click', () => mostra(actual + 1));
  // Tecles ← → quan la galeria està a la vista
  const galeria = document.getElementById('captures');
  document.addEventListener('keydown', e => {{
    if (e.target.closest('input, textarea, select, summary, [contenteditable], [role="tab"]')) return;
    const r = galeria.getBoundingClientRect();
    if (r.bottom < 0 || r.top > innerHeight) return;
    if (e.key === 'ArrowLeft') {{ e.preventDefault(); mostra(actual - 1); }}
    if (e.key === 'ArrowRight') {{ e.preventDefault(); mostra(actual + 1); }}
  }});
  // Lliscar amb el dit (mòbils i tauletes)
  let x0 = null;
  img.addEventListener('touchstart', e => {{ x0 = e.touches[0].clientX; }}, {{ passive: true }});
  img.addEventListener('touchend', e => {{
    if (x0 === null) return;
    const dx = e.changedTouches[0].clientX - x0;
    if (Math.abs(dx) > 40) mostra(actual + (dx < 0 ? 1 : -1));
    x0 = null;
  }});
}})();
</script>
</body>
</html>
"""


def pagina(t: dict, l: str, base: str, versio: str) -> str:
    android = bool(os.environ.get('COMPAS_ANDROID'))
    arm64 = bool(os.environ.get('COMPAS_ANDROID_ARM64'))
    descarrega = REPO + '/releases/latest'
    qui = ''.join(f'<p>{e(p)}</p>' for p in t['qui'])
    enllac_correu = f'<a href="mailto:{e(CORREU)}">{e(CORREU)}</a>'
    contacte = e(t['qui_contacte']).replace('%s', enllac_correu, 1) + (f' <a href="{e(FORMULARI)}">{e(t["qui_formulari"])}</a>' if FORMULARI else '')
    # Cada tipus d'entitat amb un dels colors dels cercles del logotip
    # El suro: papers clavats amb xinxetes en forma d'hexàgon, dels colors del logotip i en el mateix ordre
    # (blau, verd, groc, taronja, roig, lila)
    pin = lambda i: f'<span class="xinxeta x{i % 6 + 1}" aria-hidden="true"></span>'  # noqa: E731
    segell = f'<span class="segell" aria-hidden="true">{e(t["pagat"])}</span>'
    suro = ''.join(f'<li class="paper fulla{i + 1}">{pin(i)}<p class="paper-titol">{e(ti)}</p><p class="paper-cos">{e(cos).replace(chr(10), "<br>")}</p>'
                   + (segell if i == 1 else '') + f'<p class="porta">{e(t["porta"])} <b>{e(area)}</b></p></li>' for i, (ti, cos, area) in enumerate(t['suro']))
    tipus = ''.join(f'<li class="paper" title="{e(x[2])}">{pin(i)}{e(x[1])}</li>' for i, x in enumerate(t['tipus']))
    mesos = ''.join(f'<li class="paper">{pin(i)}<h3>{e(m)}</h3><p>{e(x)}</p></li>' for i, (m, x) in enumerate(t['any']))
    filo = ''.join(f'<li>{e(x)}</li>' for x in t['filo'])
    arees = ''.join(f'<article class="area paper">{pin(i)}<h3>{e(x[0])}</h3><p>{e(x[1])}</p></article>' for i, x in enumerate(t['areas']))
    moduls = ''.join(f'<div class="modul"><dt>{e(x[0])}</dt><dd>{e(x[1])}</dd></div>' for x in t['moduls'])
    d = lambda f: descarrega + '/download/' + f.replace('%s', e(versio))  # noqa: E731
    downloads = (f'<article><h3>Windows 10 / 11</h3><a href="{d("Compas-%s-windows.exe")}">{e(t["installer"])} <small>{e(t["installer_nota"])}</small></a></article>'
                 f'<article><h3>Linux</h3><a href="{d("compas_%s_amd64.deb")}">.deb <small>{e(t["deb"])}</small></a><a href="{d("compas-%s.x86_64.rpm")}">.rpm <small>{e(t["rpm"])}</small></a><a href="{d("Compas-%s-linux-x86_64.AppImage")}">AppImage <small>{e(t["appimage"])}</small></a></article>'
                 f'<article><h3>macOS</h3><a href="{d("Compas-%s-macos.dmg")}">.dmg <small>{e(t["mac"])}</small></a></article>'
                 + ('<article><h3>Android</h3>'
                    # Si la versió té l'APK menut (només arm64), és el principal; l'universal queda per als mòbils vells
                    + (f'<a href="{d("Compas-%s-android-arm64.apk")}">.apk <small>{e(t["android"])}</small></a>'
                       f'<a href="{d("Compas-%s-android.apk")}">.apk <small>{e(t["android_tots"])}</small></a>' if arm64
                       else f'<a href="{d("Compas-%s-android.apk")}">.apk <small>{e(t["android"])}</small></a>')
                    + '</article>' if android else ''))
    compartir = WEB + ('img/es/' if l == 'es' else 'img/ca/') + 'web-compartir.png'
    url_pagina = WEB + ('es/' if l == 'es' else '')
    passos = ''.join(f'<li><h3>{e(nom)}</h3><p>{text}</p></li>' for nom, text in t['passos'])
    req = ''.join(f'<li>{e(x)}</li>' for x in t['req'])
    comptes_cap = ''.join(f'<th>{e(c)}</th>' for c in t['comptes_cols'])
    comptes = ''.join(
        f'<tr><th>{e(f[0])}</th><td class="permis">✔</td><td class="permis' + ('">✔' if f[1] else ' no">—') + '</td><td>'
        + ('Consulta parcial' if i in (0, 1, 2) else ('✔' if i == 9 else '—')) + '</td></tr>'
        for i, f in enumerate(t['comptes']))
    faq = ''.join(f'<details><summary>{e(f[0])}</summary><p>{e(f[1])}</p></details>' for f in t['faq'])
    guia = REPO + '/blob/main/docs/' + ('guia-instalacion.md#si-windows-avisa' if l == 'es' else 'guia-installacio.md#si-windows-avisa')
    # Els manuals en PDF no es copien a la web: s'enllacen els de l'última versió publicada
    pdf = lambda f: REPO + '/releases/latest/download/' + f  # noqa: E731
    docs = ''.join(f'<li><a href="{e(pdf(x[0]))}">{e(x[1])}</a> <span class="pes">PDF</span><p>{e(x[2])}</p></li>' for x in t['docs'])
    # Galeria: una pestanya per tipus d'entitat, cadascuna amb les seues miniatures
    pestanyes, miniatures = '', ''
    primera = t['galeries'][0][2][0][0]
    for g, (_icona, nom_tipus, fotos) in enumerate(t['galeries']):
        pestanyes += (f'<button type="button" role="tab" id="pest-{g}" aria-controls="mini-{g}" aria-selected="{"true" if g == 0 else "false"}"'
                      + ('' if g == 0 else ' tabindex="-1"') + f'>{e(nom_tipus)}</button>')
        miniatures += f'<div class="panell-galeria" role="tabpanel" id="mini-{g}" aria-labelledby="pest-{g}"' + ('' if g == 0 else ' hidden') + '><ul class="miniatures">'
        for i, (c, etiqueta) in enumerate(fotos):
            src = base + 'img/' + l + '/' + c + '.webp'
            miniatures += (f'<li><button type="button" data-src="{e(src)}" data-peu="{e(t["captures"][c])}"' + (' aria-current="true"' if g == 0 and i == 0 else '')
                           + f' aria-label="{e(etiqueta + ": " + t["captures"][c])}"><img src="{e(src)}" alt="" loading="lazy"><span>{e(etiqueta)}</span></button></li>')
        miniatures += '</ul></div>'
    versio_text = t['versio'].replace('%s', versio) if versio else ''
    versio_hero = t['versio_hero_android' if android else 'versio_hero'].replace('%s', versio) if versio else ''
    return PLANTILLA.format(
        t=t, l=l, base=base, web=WEB, repo=REPO, correu=CORREU, descarrega=descarrega, qui=qui, contacte=contacte, tipus=tipus, filo=filo,
        arees=arees, moduls=moduls, downloads=downloads, compartir=compartir, urlPagina=url_pagina, passos=passos, req=req,
        comptesCap=comptes_cap, mesos=mesos, suro=suro, pin1=pin(0), pin3=pin(2), pin6=pin(5), comptes=comptes, faq=faq, guia=guia, docs=docs, pestanyes=pestanyes, miniatures=miniatures,
        primera=primera, peu_primera=t['captures'][primera], versioText=versio_text, versioHero=versio_hero, any=datetime.date.today().year)


def pestanya_nova(html: str) -> str:
    """Els enllaços que porten fora de la pàgina (GitHub, PDF, formulari…) s'obrin en una pestanya nova"""
    def canvia(m):
        href = m.group(2)
        fora = re.match(r'^https?://', href) or href.endswith('.pdf')
        if not fora or 'target=' in m.group(0):
            return m.group(0)
        return f'<a {m.group(1)}href="{href}"{m.group(3)} target="_blank" rel="noopener">'
    return re.sub(r'<a\s([^>]*?)href="([^"]+)"([^>]*)>', canvia, html)


def main():
    eixida = Path(sys.argv[1] if len(sys.argv) > 1 else ARREL / '_site')
    textos = json.loads((EINES / 'web-textos.json').read_text())
    versio = versio_programa()
    for d in ('', 'es', 'img/ca', 'img/es', 'fonts'):
        (eixida / d).mkdir(parents=True, exist_ok=True)
    shutil.copy(EINES / 'logo' / 'simbol.png', eixida / 'img' / 'simbol.png')
    shutil.copy(EINES / 'logo' / 'simbol.ico', eixida / 'img' / 'simbol.ico')
    shutil.copy(EINES / 'web.css', eixida / 'estil.css')
    # Tipografies lliures (SIL OFL) servides des de la mateixa web: cap petició a servidors de tercers
    for f in sorted((EINES / 'fonts').iterdir()):
        shutil.copy(f, eixida / 'fonts' / f.name)
    for l in ('ca', 'es'):
        for c in CAPTURES:
            shutil.copy(ARREL / 'docs' / 'imatges' / l / f'{c}.webp', eixida / 'img' / l / f'{c}.webp')
        shutil.copy(ARREL / 'docs' / 'imatges' / l / 'web-compartir.png', eixida / 'img' / l / 'web-compartir.png')
    (eixida / 'index.html').write_text(pestanya_nova(pagina(textos['ca'], 'ca', '', versio)))
    (eixida / 'es' / 'index.html').write_text(pestanya_nova(pagina(textos['es'], 'es', '../', versio)))
    (eixida / '.nojekyll').write_text('')
    print(f'Web generada a {eixida}')


if __name__ == '__main__':
    main()
