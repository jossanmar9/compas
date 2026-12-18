#!/usr/bin/env python3
"""
Genera les captures de pantalla dels manuals i de la web (docs/imatges/ca i docs/imatges/es) amb l'app de Compàs 3.

Prepara unes entitats grans inventades (eines/entitat-gran.php, amb PHP), obri l'app de desenvolupament en una
pantalla virtual (Xvfb) i li passa la llista de pantalles (COMPAS_CAPTURES): l'app hi va una per una, fa el que cal
(escriure en el cercador, obrir l'ajuda, ressaltar un botó en taronja…) i en guarda la imatge. Després es retallen
i es guarden en WebP.

Només funciona en Linux. Requisits: PHP 8.1+ (pdo_sqlite, mbstring), Xvfb, ImageMagick (import), Python 3 amb Pillow,
i l'app compilada en mode de desenvolupament:
    cd rust/ui && npm run build && cd .. && cargo build -p compas-app --features tauri/custom-protocol
Ús (des de l'arrel del repositori):
    python3 eines/captures.py               totes les captures, en valencià i castellà
    python3 eines/captures.py ca            només en valencià
    python3 eines/captures.py 07 12-15      només estes (les altres no es toquen)
    python3 eines/captures.py web           només les de la web
    python3 eines/captures.py --totes       les torna a desar encara que no hagen canviat

Una captura només es torna a desar si la pantalla ha canviat de veres (no per la data del dia o un número),
perquè el repositori no cresca a cada versió.

© 2026 José Vicente Sanjuan · SPDX-License-Identifier: AGPL-3.0-or-later
"""
import http.cookiejar
import json
import os
import re
import shutil
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

ARREL = Path(__file__).resolve().parent.parent
EIXIDA = ARREL / 'docs' / 'imatges'
APP = ARREL / 'rust' / 'target' / 'debug' / 'compas-app'
# La finestra de l'app fa 1200×800; es captura al doble (GDK_SCALE=2) i es guarda a 1,5 vegades
ESCALA = 2
AMPLE, ALT = 1200, 800
EIXIDA_ESCALA = 1.5
MENU = 236  # amplada del menú lateral (es lleva en les captures del manual)
QUALITAT = 82
LLINDAR = 0.004
PANTALLA = ':79'
USUARI, CONTRASENYA = 'admin', 'contrasenya1'

TEXTOS = {
    'ca': dict(carpeta='E:\\Còpies Compàs', dades='C:\\Users\\Secretaria\\AppData\\Roaming\\io.github.jossanmar9.compas'),
    'es': dict(carpeta='E:\\Copias Compàs', dades='C:\\Users\\Secretaria\\AppData\\Roaming\\io.github.jossanmar9.compas'),
}
NOMS_TIPUS = {'club_esportiu': ('Club Esportiu La Plana', 'Club Deportivo La Plana'), 'falla': ('Falla Plaça Major', 'Falla Plaza Mayor')}

FILTRE: list[str] = []
IDIOMES = ['ca', 'es']


def cal_desar(nom: str) -> bool:
    """Si s'han demanat només unes captures (per número, interval o «web»), si esta n'és una"""
    if not FILTRE:
        return True
    num = re.match(r'(\d+)', nom)
    for f in FILTRE:
        if f == 'web' and nom.startswith('web-'):
            return True
        if num and re.fullmatch(r'\d+', f) and int(f) == int(num.group(1)):
            return True
        if num and re.fullmatch(r'\d+-\d+', f):
            a, b = map(int, f.split('-'))
            if a <= int(num.group(1)) <= b:
                return True
    return False


def desa(im: Image.Image, desti: Path) -> bool:
    """Guarda la captura només si ha canviat de veres respecte de la que ja hi ha"""
    if desti.exists() and '--totes' not in sys.argv:
        try:
            abans = Image.open(desti).convert('RGB')
            if abans.size == im.size:
                dif = ImageChops.difference(abans, im).convert('L').point(lambda v: 255 if v > 40 else 0)
                if dif.histogram()[255] <= LLINDAR * im.width * im.height:
                    return False
        except OSError:
            pass
    desti.parent.mkdir(parents=True, exist_ok=True)
    if desti.suffix == '.png':
        im.save(desti)
    else:
        im.save(desti, 'WEBP', quality=QUALITAT, method=6)
    return True


def retalla_buit(im: Image.Image, marge: int = 40) -> Image.Image:
    """Lleva el fons buit de baix perquè la captura s'ajuste al contingut"""
    fons = im.getpixel((im.width - 4, im.height - 4))
    dif = ImageChops.difference(im, Image.new('RGB', im.size, fons)).convert('L').point(lambda v: 255 if v > 12 else 0)
    caixa = dif.getbbox()
    if not caixa:
        return im
    baix = min(im.height, caixa[3] + marge)
    return im.crop((0, 0, im.width, baix)) if baix < im.height - 10 else im


def port_lliure() -> int:
    with socket.socket() as s:
        s.bind(('127.0.0.1', 0))
        return s.getsockname()[1]


def logo(desti: Path, inicials: str, fons: str, or_: str) -> None:
    """Un logotip inventat per a l'entitat d'exemple"""
    im = Image.new('RGBA', (400, 400), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.ellipse((10, 10, 390, 390), fill=fons)
    d.ellipse((34, 34, 366, 366), outline=or_, width=8)
    for y in (150, 180, 210, 240, 270):
        d.line((70, y, 330, y), fill='#2c4a7a', width=3)
    try:
        f = ImageFont.truetype(str(ARREL / 'eines' / 'fonts' / 'bricolage-grotesque.woff'), 150)
    except OSError:
        f = ImageFont.load_default()
    d.text((200, 205), inicials, fill=or_, font=f, anchor='mm')
    im.save(desti)


def entitat(idioma: str, tipus: str = 'societat_musical', nom: str = 'Compàs') -> Path:
    """Una carpeta de dades amb una entitat gran inventada (feta amb la versió PHP i eines/entitat-gran.php)"""
    dades = Path(tempfile.mkdtemp(prefix=f'compas-captures-{idioma}-'))
    port = port_lliure()
    entorn = dict(os.environ, COMPAS_DADES=str(dades), COMPAS_TOKEN='captures')
    srv = subprocess.Popen(['php', '-S', f'127.0.0.1:{port}', '-t', 'app', 'app/index.php'], cwd=ARREL, env=entorn,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        url = f'http://127.0.0.1:{port}/'
        for _ in range(100):
            try:
                urllib.request.urlopen(url, timeout=1).read()
                break
            except OSError:
                time.sleep(0.1)
        op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
        h = op.open(url).read().decode()
        csrf = re.search(r'name="_csrf" value="([^"]+)"', h).group(1)
        op.open(url, urllib.parse.urlencode(dict(_csrf=csrf, societat_nom=nom, tipus_entitat=tipus, idioma=idioma, usuari=USUARI,
                                                 contrasenya=CONTRASENYA, contrasenya2=CONTRASENYA, usuari2='secretaria',
                                                 contrasenya_b='contrasenya2', contrasenya_b2='contrasenya2', accepta_avis='1')).encode()).read()
    finally:
        srv.terminate()
        srv.wait()
    subprocess.run(['php', str(ARREL / 'eines' / 'entitat-gran.php')], env=entorn, check=True, stdout=subprocess.DEVNULL)
    if tipus == 'societat_musical':
        logo(dades / 'logo.png', 'UM', '#14284b', '#e8a33d')
    externa = dades / 'usb'
    externa.mkdir()
    db = sqlite3.connect(dades / 'compas.db')
    db.execute("insert into config(clau, valor) values('copia_externa', ?) on conflict(clau) do update set valor = excluded.valor", [str(externa)])
    db.commit()
    db.close()
    return dades


def extracte_banc(db: Path, desti: Path) -> None:
    """Un extracte del banc inventat (Norma 43) amb l'última remesa cobrada, dues devolucions i dos moviments que falten"""
    c = sqlite3.connect(db)
    rid, ref, data, total = c.execute(
        "select re.id, re.referencia, re.data_cobrament, sum(r.import) from remeses re join rebuts r on r.remesa_id = re.id "
        "where re.estat = 'cobrada' group by re.id order by re.data_cobrament desc limit 1").fetchone()
    rebuts = c.execute("select id, numero, import from rebuts where remesa_id = ? and estat = 'pagat' order by id limit 2", [rid]).fetchall()
    c.close()
    a, m, d = data.split('-')
    dia = lambda n: f'{a[2:]}{m}{min(28, int(d) + n):02d}'
    lin = lambda s: s.ljust(80)[:80] + '\r\n'
    imp = lambda x: f'{round(abs(x) * 100):014d}'
    l22 = lambda dt, dh, x, conc='03': lin(f"22    0418{dt}{dt}{conc}000{dh}{imp(x)}{0:010d}{'':12}{'':16}")
    l23 = lambda x, y='': lin(f'2301{x:<38}{y:<38}')
    referencia = lambda r: f"R{r[0]}-{r[1].replace('/', '-')}"[:35]
    s = lin(f'11210004180200051332{a[2:]}{m}01{a[2:]}{m}28' + '2' + imp(8000) + '978')
    s += l22(dia(0), '2', total) + l23('ABONO REMESA RECIBOS SEPA', ref)
    s += l22(dia(4), '1', rebuts[0][2]) + l23('DEVOLUCION RECIBO SEPA', referencia(rebuts[0])) + l23('MOTIVO AM04')
    s += l22(dia(7), '1', rebuts[1][2]) + l23('DEVOLUCION RECIBO SEPA', referencia(rebuts[1])) + l23('MOTIVO MD06')
    s += l22(dia(9), '2', 300, '07') + l23('TRANSFERENCIA AJUNTAMENT', 'CONCERT SANTA CECILIA')
    s += l22(dia(12), '1', 12.10, '17') + l23('COMISION MANTENIMIENTO')
    final = 8000 + total + 300 - rebuts[0][2] - rebuts[1][2] - 12.10
    s += lin(f'33210004180200051332{3:05d}{imp(rebuts[0][2] + rebuts[1][2] + 12.10)}{2:05d}{imp(total + 300)}2{imp(final)}978')
    desti.write_bytes(s.encode('latin-1'))


def ids(db: Path) -> dict:
    """Els identificadors que necessiten les rutes (un alumne amb família, un grup, la loteria…)"""
    c = sqlite3.connect(db)
    v = lambda q: (c.execute(q).fetchone() or [None])[0]
    curs = v('select id from cursos where actual = 1')
    r = dict(
        curs=curs,
        persona=v("select p.id from persones p join socis s on s.persona_id = p.id join membres m on m.persona_id = p.id "
                  "where p.email is not null and p.telefon is not null and s.estat = 'actiu' order by p.id limit 1 offset 3"),
        alumne=v(f"""select m.alumne_id from matricules m join matricula_grups mg on mg.matricula_id = m.id where m.curs_id = {curs}
                     and m.alumne_id in (select alumne_id from tutories group by alumne_id having count(*) = 2)
                     group by m.alumne_id having count(*) >= 3 order by m.alumne_id limit 1"""),
        grup=v(f"select g.id from grups g join assignatures a on a.id = g.assignatura_id where g.curs_id = {curs} and a.tipus = 'llenguatge' order by g.id limit 1 offset 2"),
        loteria=v("select id from loteries order by id desc limit 1"),
        remesa=v("select id from remeses where estat = 'preparada' order by id desc limit 1") or v('select max(id) from remeses'),
        subvencio=v('select id from subvencions order by id desc limit 1'),
        activitat=v("select id from activitats order by (select count(*) from activitat_inscripcions i where i.activitat_id = activitats.id) desc limit 1"),
        agrupacio=v("select id from agrupacions order by id limit 1"),
    )
    r['periode'] = v(f"select id from periodes where curs_id = {curs} order by ordre limit 1")
    c.close()
    return r


# Les captures del manual: (nom, ruta, accions). Es retallen sense el menú lateral.
def pla_manual(i: dict, banc: Path) -> list:
    return [
        ('03-inici', '#/inici', []),
        ('04-inici-grafica', '#/inici', ['baix']),
        ('05-cerca', '#/socis', ['cerca:ferrer']),
        ('06-ajuda', '#/llista?e=rebuts', ['ajuda']),
        ('07-persones', '#/persones', []),
        ('08-persona-nova', '#/persona-form', []),
        ('09-persona-fitxa', f"#/persona?id={i['persona']}", ['marca:.que-fer']),
        ('10-persona-fitxes', f"#/persona?id={i['persona']}", ['scroll:640']),
        ('11-socis', '#/socis', []),
        ('12-soci-nou', '#/soci-form', []),
        ('13-alta-alumne', '#/alta-alumne', []),
        ('14-alumne-fitxa', f"#/fila?e=alumnes&id={i['alumne']}", []),
        ('15-grups', '#/llista?e=grups', []),
        ('16-horari', '#/horari', []),
        ('17-notes', f"#/notes?grup={i['grup']}&periode={i['periode']}", []),
        ('18-butlletins', '#/butlletins', []),
        ('19-passa-curs', f"#/passa-curs?curs={i['curs']}", []),
        ('20-agrupacio', f"#/fila?e=agrupacions&id={i['agrupacio']}", []),
        ('21-repertori', '#/repertori', []),
        ('22-cessio-nova', '#/fila-form?e=cessions', []),
        ('23-cessions', '#/llista?e=cessions', []),
        ('24-uniformes', '#/llista?e=uniformes', []),
        ('25-economia', '#/economia', []),
        ('26-economia-grafica', '#/economia', ['baix']),
        ('27-tarifes', '#/llista?e=tarifes', []),
        ('28-genera-rebuts', '#/genera-rebuts', []),
        ('29-rebuts', '#/llista?e=rebuts&filtre=per_cobrar', []),
        ('30-remeses', '#/remeses', []),
        ('31-remesa', f"#/remesa?id={i['remesa']}", []),
        ('32-banc', f'#/banc?fitxer={banc}', []),
        ('33-banc-moviments', f'#/banc?fitxer={banc}', ['scroll:560']),
        ('34-caixa', '#/caixa', []),
        ('35-pressupost', '#/pressupost', ['clic:.barra-filtres button.secundari', 'espera:800']),
        ('36-loteria', f"#/loteria?id={i['loteria']}", []),
        ('37-loteria-entrega', f"#/loteria?id={i['loteria']}", ['scroll:500']),
        ('38-subvencio', f"#/fila?e=subvencions&id={i['subvencio']}", []),
        ('39-junta', '#/junta', []),
        ('40-activitat', f"#/fila?e=activitats&id={i['activitat']}", []),
        ('41-comunicats', '#/comunicats', []),
        ('42-documents', '#/llista?e=documents', []),
        ('43-llistats', '#/llistats', []),
        ('44-importa', '#/importa', []),
        ('45-ajustos', '#/ajustos', []),
        ('46-configuracio', '#/configuracio', []),
        ('47-usuaris', '#/usuaris', []),
        ('48-copies', '#/copies', []),
        ('49-proteccio', '#/proteccio-dades', []),
        ('50-compte', '#/compte', []),
    ]


# Les de la web: la finestra sencera
def pla_web(i: dict, banc: Path) -> list:
    return [
        ('web-inici', '#/inici', []),
        ('web-persona', f"#/persona?id={i['persona']}", []),
        ('web-socis', '#/socis', []),
        ('web-alumne', f"#/fila?e=alumnes&id={i['alumne']}", []),
        ('web-horari', '#/horari', []),
        ('web-notes', f"#/notes?grup={i['grup']}&periode={i['periode']}", []),
        ('web-agrupacio', f"#/fila?e=agrupacions&id={i['agrupacio']}", []),
        ('web-repertori', '#/repertori', []),
        ('web-economia', '#/economia', ['baix']),
        ('web-rebuts', '#/genera-rebuts', []),
        ('web-remesa', f"#/remesa?id={i['remesa']}", []),
        ('web-banc', f'#/banc?fitxer={banc}', []),
        ('web-pressupost', '#/pressupost', ['clic:.barra-filtres button.secundari', 'espera:800']),
        ('web-loteria', f"#/loteria?id={i['loteria']}", []),
        ('web-junta', '#/junta', []),
        ('web-llistat', '#/llistats', []),
        ('web-copies', '#/copies', []),
    ]


def pla_tipus(tipus: str) -> list:
    return {
        'club_esportiu': [('web-club-inici', '#/inici', []), ('web-club', '#/llista?e=llicencies', []),
                          ('web-club-equip', '#/fila?e=agrupacions&id=1', []), ('web-activitat', '#/fila?e=activitats&id=1', []),
                          ('web-club-socis', '#/socis', []), ('web-club-horari', '#/horari', [])],
        'falla': [('web-falla', '#/inici', []), ('web-falla-carrecs', '#/llista?e=carrecs_festa', []),
                  ('web-falla-socis', '#/socis', []), ('web-falla-loteria', '#/llista?e=loteries', []),
                  ('web-falla-activitat', '#/fila?e=activitats&id=1', []), ('web-falla-economia', '#/economia', [])],
    }[tipus]


def locales() -> dict:
    """Les dates dels formularis ixen en el format del sistema: es preparen les llengües si no hi són"""
    loc = Path(tempfile.gettempdir()) / 'compas-locales'
    if not (loc / 'es_ES.UTF-8').exists() and shutil.which('localedef'):
        loc.mkdir(exist_ok=True)
        for l in ('ca_ES', 'es_ES'):
            subprocess.run(['localedef', '-i', l, '-f', 'UTF-8', str(loc / f'{l}.UTF-8')], stderr=subprocess.DEVNULL)
    return {'LOCPATH': str(loc)} if (loc / 'es_ES.UTF-8').exists() else {}


def executa(dades: Path, passos: list, idioma: str, entra: bool = True, entorn_extra: dict | None = None,
            camins: list | None = None) -> dict:
    """Obri l'app amb estes dades, fa les captures i torna {nom: imatge}"""
    tmp = Path(tempfile.mkdtemp(prefix='compas-png-'))
    pla = dict(passos=[dict(ruta=r, fitxer=str(tmp / f'{n}.png'), accions=a) for n, r, a in passos],
               camins=(camins or []) + [[str(dades / 'usb'), TEXTOS[idioma]['carpeta']], [str(dades), TEXTOS[idioma]['dades']]])
    if entra:
        pla.update(usuari=USUARI, contrasenya=CONTRASENYA)
    fitxer_pla = tmp / 'pla.json'
    fitxer_pla.write_text(json.dumps(pla))
    subprocess.run(['pkill', '-f', f'Xvfb {PANTALLA}'], stderr=subprocess.DEVNULL)
    x = subprocess.Popen(['Xvfb', PANTALLA, '-screen', '0', f'{AMPLE * ESCALA}x{ALT * ESCALA}x24'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1)
    entorn = dict(os.environ, DISPLAY=PANTALLA, COMPAS_DADES=str(dades), COMPAS_CAPTURES=str(fitxer_pla), GDK_SCALE=str(ESCALA),
                  WEBKIT_DISABLE_COMPOSITING_MODE='1', LIBGL_ALWAYS_SOFTWARE='1', **locales(),
                  LANG='ca_ES.UTF-8' if idioma == 'ca' else 'es_ES.UTF-8', LC_ALL='ca_ES.UTF-8' if idioma == 'ca' else 'es_ES.UTF-8',
                  **(entorn_extra or {}))
    app = subprocess.Popen([str(APP)], env=entorn, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        app.wait(timeout=60 + 12 * len(passos))
    except subprocess.TimeoutExpired:
        print('  L\'app no ha acabat a temps', file=sys.stderr)
    finally:
        app.kill()
        x.kill()
    res = {}
    for n, _, _ in passos:
        f = tmp / f'{n}.png'
        if f.exists():
            res[n] = Image.open(f).convert('RGB').crop((0, 0, AMPLE * ESCALA, ALT * ESCALA))
    shutil.rmtree(tmp, ignore_errors=True)
    return res


def guarda(imatges: dict, idioma: str, manual: bool) -> None:
    for nom, im in imatges.items():
        if not cal_desar(nom):
            continue
        if manual:
            im = retalla_buit(im.crop((MENU * ESCALA, 0, im.width, im.height)))
        mida = (round(im.width * EIXIDA_ESCALA / ESCALA), round(im.height * EIXIDA_ESCALA / ESCALA))
        im = im.resize(mida, Image.LANCZOS)
        nova = desa(im, EIXIDA / idioma / f'{nom}.webp')
        print(f'  {idioma}/{nom}.webp  {im.width}x{im.height}' + ('' if nova else '  (igual, no es toca)'))


def imatge_compartir(l: str) -> None:
    """La imatge que es veu quan s'envia l'enllaç de la web (WhatsApp, correu, xarxes): 1200x630"""
    fonts = ARREL / 'eines' / 'fonts'
    titol = ImageFont.truetype(str(fonts / 'bricolage-grotesque.woff'), 74)
    text = ImageFont.truetype(str(fonts / 'atkinson-hyperlegible-regular.woff'), 27)
    marca = ImageFont.truetype(str(fonts / 'bricolage-grotesque.woff'), 40)
    im = Image.new('RGB', (1200, 630), '#14284b')
    d = ImageDraw.Draw(im)
    for y in range(470, 590, 24):  # pentagrama
        d.line((0, y, 1200, y), fill='#22396a', width=2)
    captura = Image.open(EIXIDA / l / 'web-inici.webp').convert('RGB').resize((720, 480), Image.LANCZOS)
    vora = Image.new('RGB', (captura.width + 8, captura.height + 8), '#e8a33d')
    vora.paste(captura, (4, 4))
    im.paste(vora, (640, 100))
    icona = Image.open(ARREL / 'rust' / 'app' / 'icons' / '128x128.png').convert('RGBA').resize((64, 64), Image.LANCZOS)
    im.paste(icona, (60, 60), icona)
    d.text((140, 92), 'Compàs', font=marca, fill='#ffffff', anchor='lm')
    linies = ['Tota l\'associació', 'en un sol', 'programa.'] if l == 'ca' else ['Toda la asociación', 'en un solo', 'programa.']
    for i, li in enumerate(linies):
        d.text((60, 190 + i * 82), li, font=titol, fill='#ffffff')
    sub = ('Gratuït · Sense núvol', 'Sense recollir cap dada', 'Windows, Linux i macOS') if l == 'ca' else \
          ('Gratuito · Sin nube', 'Sin recoger ningún dato', 'Windows, Linux y macOS')
    for i, li in enumerate(sub):
        d.text((60, 455 + i * 38), li, font=text, fill='#e8a33d' if i < 2 else '#c9d3e3')
    nova = desa(im, EIXIDA / l / 'web-compartir.png')
    print(f'  {l}/web-compartir.png' + ('' if nova else '  (igual, no es toca)'))


def main():
    for a in sys.argv[1:]:
        if a in ('ca', 'es'):
            IDIOMES[:] = [a]
        elif not a.startswith('--'):
            FILTRE.append(a)
    if not APP.exists():
        sys.exit(f'Falta l\'app de desenvolupament ({APP}). Compila-la primer (vegeu l\'ajuda d\'este fitxer).')
    for l in IDIOMES:
        print(f'— {l}')
        # Primera vegada: la configuració inicial, sense dades i amb les de la versió 2
        if cal_desar('01-configuracio-inicial') or cal_desar('02-entrada'):
            buida = Path(tempfile.mkdtemp(prefix='compas-buida-'))
            idioma = [f'tria:#idioma={l}', 'espera:1500']
            guarda(executa(buida, [('01-configuracio-inicial', '', idioma)], l, entra=False), l, manual=False)
            shutil.rmtree(buida, ignore_errors=True)
        dades = entitat(l, nom='Compàs')
        if cal_desar('02-entrada'):
            anterior = Path(tempfile.mkdtemp(prefix='compas-anterior-'))
            (anterior / 'compas' / 'dades').mkdir(parents=True)
            shutil.copy(dades / 'compas.db', anterior / 'compas' / 'dades' / 'compas.db')
            buida = Path(tempfile.mkdtemp(prefix='compas-buida-'))
            guarda(executa(buida, [('02-dades-anteriors', '', [f'tria:#idioma={l}', 'espera:1500'])], l, entra=False,
                           entorn_extra=dict(XDG_DATA_HOME=str(anterior)),
                           camins=[[str(anterior / 'compas' / 'dades'), 'C:\\Users\\Secretaria\\AppData\\Local\\Programs\\Compas\\data'],
                                   ['/compas.db', '\\compas.db']]), l, manual=False)
            guarda(executa(dades, [('02-entrada', '', [])], l, entra=False), l, manual=False)
            shutil.rmtree(anterior, ignore_errors=True)
            shutil.rmtree(buida, ignore_errors=True)
        banc = dades / 'extracte.n43'
        extracte_banc(dades / 'compas.db', banc)
        i = ids(dades / 'compas.db')
        manual = [p for p in pla_manual(i, banc) if cal_desar(p[0])]
        web = [p for p in pla_web(i, banc) if cal_desar(p[0])]
        if manual:
            guarda(executa(dades, manual, l), l, manual=True)
        if web:
            guarda(executa(dades, web, l), l, manual=False)
            if cal_desar('web-compartir'):
                imatge_compartir(l)
        shutil.rmtree(dades, ignore_errors=True)
        for tipus in ('club_esportiu', 'falla'):
            fotos = [p for p in pla_tipus(tipus) if cal_desar(p[0])]
            if not fotos:
                continue
            d = entitat(l, tipus, NOMS_TIPUS[tipus][l == 'es'])
            guarda(executa(d, fotos, l), l, manual=False)
            shutil.rmtree(d, ignore_errors=True)


if __name__ == '__main__':
    main()
