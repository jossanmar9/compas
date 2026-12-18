#!/usr/bin/env python3
"""
Compatibilitat entre la versió PHP i la de Rust: les dues han de poder obrir les mateixes dades.

 1. PHP → Rust: Compàs (PHP) s'instal·la amb dades d'exemple; Rust obri eixa base de dades, entra amb el
    mateix usuari i contrasenya, la llig i hi afig una persona i un soci.
 2. I tornada a PHP: PHP torna a obrir-la i veu el que ha fet Rust.
 3. Escola: Rust posa notes, dona d'alta un alumne i passa de curs, i PHP ho veu.
 4. Rust → PHP: Rust configura una entitat nova i PHP hi entra amb la contrasenya feta per Rust.

Ús (des de l'arrel del repositori): python3 rust/proves/compatibilitat.py
SPDX-License-Identifier: AGPL-3.0-or-later
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request
import http.cookiejar
from pathlib import Path

ARREL = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ARREL / 'tests'))
from integracio import Compas, port_lliure  # noqa: E402

fallades = []


def ok(cond, nom):
    print(('  ok  ' if cond else '  FALLA ') + nom)
    if not cond:
        fallades.append(nom)


def rust(*args):
    r = subprocess.run(['cargo', 'run', '-q', '--example', 'prova_bd', '--', *args], cwd=ARREL / 'rust',
                       capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stderr)
        raise SystemExit('Rust ha fallat')
    return json.loads(r.stdout.strip().splitlines()[-1])


class PHP:
    """Un servidor de PHP sobre una carpeta de dades que ja existeix"""

    def __init__(self, dades):
        self.port = port_lliure()
        self.url = f'http://127.0.0.1:{self.port}/'
        self.srv = subprocess.Popen(['php', '-S', f'127.0.0.1:{self.port}', '-t', str(ARREL / 'app'), str(ARREL / 'app' / 'index.php')],
                                    env=dict(os.environ, COMPAS_DADES=str(dades)), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            try:
                urllib.request.urlopen(self.url, timeout=1).read()
                break
            except Exception:
                time.sleep(0.1)
        self.op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))

    def obri(self, q='', dades=None):
        return self.op.open(self.url + ('?' + q if q else ''), urllib.parse.urlencode(dades).encode() if dades else None).read().decode()

    def entra(self, usuari, contrasenya):
        h = self.obri('r=entrada')
        tok = re.search(r'name="_csrf" value="([^"]+)"', h).group(1)
        return self.obri('r=entrada', {'_csrf': tok, 'usuari': usuari, 'contrasenya': contrasenya})

    def tanca(self):
        self.srv.terminate()
        self.srv.wait()


print('PHP → Rust')
c = Compas('ca', True)
c.srv.terminate()
c.srv.wait()
bd = Path(c.dades) / 'compas.db'
r = rust('llig', str(bd), 'admin', 'contrasenya-llarga1')
ok(r['persones'] > 10, f"Rust llig les persones de PHP ({r['persones']})")
ok(r['socis'] > 5, f"Rust llig els socis de PHP ({r['socis']})")
ok(r['numero'] == r['seguent'], f"el soci nou té el número següent ({r['numero']})")

print('Rust → PHP (les mateixes dades)')
p = PHP(c.dades)
h = p.entra('admin', 'contrasenya-llarga1')
ok('Prova Compatible' in p.obri('r=llista&e=persones&q=Compatible'), 'PHP veu la persona feta amb Rust')
ok(f">{r['numero']}<" in p.obri('r=llista&e=socis&q=Compatible') or r['numero'] in p.obri('r=llista&e=socis&q=Compatible'), 'PHP veu el soci fet amb Rust')
ok('Fatal error' not in p.obri('r=inici') and 'Warning' not in p.obri('r=inici'), 'PHP obri la base de dades sense errors')
p.tanca()

print('Escola: Rust treballa sobre les dades de PHP i PHP ho veu')
r = rust('escola', str(bd), 'admin', 'contrasenya-llarga1')
ok(r['alumnes'] >= 5 and r['grups'] >= 3, f"Rust llig l'alumnat ({r['alumnes']}) i els grups ({r['grups']}) de PHP")
ok(r['nota'] is not None, 'Rust desa una qualificació')
ok(r['butlletins'] >= r['alumnes'], f"Rust prepara els butlletins ({r['butlletins']})")
p = PHP(c.dades)
p.entra('admin', 'contrasenya-llarga1')
h = p.obri(f"r=notes&grup={r['nota']['grup']}&periode={r['nota']['periode']}")
ok('Excel·lent (Rust)' in h and 'Posada amb Rust' in h, 'PHP veu la qualificació posada amb Rust')
h = p.obri(f"r=fitxa&e=alumnes&id={r['alumne']}")
ok('Feta en Rust' in h and '987654' in h, "PHP veu l'alumna donada d'alta amb Rust")
ok('Mare' in p.obri(f"r=llista&e=tutories&q=Rust") or 'Feta en Rust' in p.obri('r=llista&e=tutories'), 'PHP veu la mare (tutoria) feta amb Rust')
h = p.obri(f"r=fitxa&e=cursos&id={r['curs_nou_id']}")
ok(r['curs_nou'] in h and 'Fatal error' not in h, f"PHP veu el curs nou ({r['curs_nou']})")
h = p.obri(f"r=butlleti&imprimir=1&curs={r['curs']}&ambit=tots")
ok('Excel·lent (Rust)' in h and 'Fatal error' not in h, 'PHP imprimeix el butlletí amb la nota de Rust')
p.tanca()
shutil.rmtree(c.dades, ignore_errors=True)

print('Economia: Rust fa una remesa sobre les dades de PHP i els dos calculen el mateix')
c = Compas('ca', True)
c.srv.terminate()
c.srv.wait()
bd = Path(c.dades) / 'compas.db'
xml = Path(c.dades) / 'rust.xml'
r = rust('economia', str(bd), 'admin', 'contrasenya-llarga1', str(xml))
ok(r['rebuts_remesa'] > 0, f"Rust prepara una remesa amb els rebuts domiciliats de PHP ({r['rebuts_remesa']})")
p = PHP(c.dades)
p.entra('admin', 'contrasenya-llarga1')
xml_php = p.obri(f"r=remesa_xml&id={r['remesa']}")
sense_hora = lambda x: re.sub(r'<CreDtTm>[^<]*</CreDtTm>', '', x).strip()
ok(sense_hora(xml_php) == sense_hora(xml.read_text()), 'El fitxer XML de la remesa és idèntic al de PHP')
h = p.obri(f"r=loteria&id={r['loteria']}")
ok(all(x in h for x in r['lot']), f"PHP i Rust donen els mateixos diners de la loteria ({', '.join(r['lot'])})")
h = p.obri(f"r=caixa&any={r['any']}")
ok(all(x in h for x in r['caixa']), f"PHP i Rust donen el mateix llibre de caixa ({', '.join(r['caixa'])})")
h = p.obri('r=economia')
ok(r['per_cobrar'] in h, f"PHP i Rust donen el mateix pendent de cobrar ({r['per_cobrar']})")
p.tanca()
shutil.rmtree(c.dades, ignore_errors=True)

print('La resta de mòduls: Rust llig totes les entitats de PHP i PHP veu el que fa Rust')
c = Compas('ca', True)
c.srv.terminate()
c.srv.wait()
bd = Path(c.dades) / 'compas.db'
fitxer = Path(c.dades) / 'acta-rust.txt'
fitxer.write_text('Acta feta amb Rust · àèí')
r = rust('totes', str(bd), 'admin', 'contrasenya-llarga1', str(fitxer))
plenes = [k for k, n in r['comptes'].items() if n > 0]
ok(len(r['comptes']) >= 47, f"Rust llig les {len(r['comptes'])} entitats sense errors ({len(plenes)} amb dades d'exemple)")
p = PHP(c.dades)
p.entra('admin', 'contrasenya-llarga1')
h = p.obri(f"r=fitxa&e=obres&id={r['obra']}")
ok('Obra feta amb Rust' in h and 'Fatal error' not in h, "PHP veu l'obra feta amb Rust")
ok(p.obri(f"r=document_fitxer&id={r['doc']}") == fitxer.read_text(), 'PHP serveix el fitxer que ha guardat Rust')
p.tanca()
shutil.rmtree(c.dades, ignore_errors=True)

print('Entitat nova feta amb Rust → PHP')
d = Path(tempfile.mkdtemp(prefix='compas-rust-'))
r = rust('nova', str(d / 'compas.db'))
ok(re.fullmatch(r'[A-Z2-9]{4}(-[A-Z2-9]{4}){3}', r['codi']) is not None, 'codi de recuperació')
p = PHP(d)
h = p.entra('admin', 'contrasenya-rust')
ok('Entitat feta amb Rust' in h and 'r=eixir' in h, 'PHP entra amb la contrasenya feta per Rust')
ok('Feta en Rust' in p.obri('r=llista&e=persones'), 'PHP veu la persona feta amb Rust')
ok('Fatal error' not in p.obri('r=llista&e=socis'), 'llista de socis sense errors')
p.tanca()
p = PHP(d)
ok('r=eixir' in p.entra('secre', 'secre-rust-1'), 'PHP entra amb un usuari creat amb Rust')
p.tanca()
shutil.rmtree(d, ignore_errors=True)

print('Còpies xifrades (el mateix format a les dues versions)')
d = Path(tempfile.mkdtemp(prefix='compas-xifrat-'))
clar = d / 'clar.db'
clar.write_bytes(os.urandom(1_200_000))  # més d'un bloc
PHP_XIFRAT = """<?php
$cfg = [];
function config($k, $d = null) { global $cfg; return $cfg[$k] ?? $d; }
function desa_config($k, $v) { global $cfg; $cfg[$k] = $v; }
require '%s/src/xifrat.php';
[$ordre, $o, $desti, $c] = array_slice($argv, 1);
if ($ordre === 'xifra') { configura_xifrat($c); echo xifra_fitxer($o, $desti) ? 'ok' : 'no'; }
else { echo desxifra_fitxer($o, $desti, $c) ? 'ok' : 'no'; }
""" % ARREL
(d / 'x.php').write_text(PHP_XIFRAT)
def php_xifrat(*a):
    return subprocess.run(['php', str(d / 'x.php'), *a], capture_output=True, text=True).stdout.strip()
ok(php_xifrat('xifra', str(clar), str(d / 'php.xifrat'), 'clau-compartida') == 'ok', 'PHP xifra')
ok(rust('desxifra', str(d / 'php.xifrat'), str(d / 'de-php.db'), 'clau-compartida')['ok'] and (d / 'de-php.db').read_bytes() == clar.read_bytes(),
   'Rust desxifra el que ha xifrat PHP')
ok(not rust('desxifra', str(d / 'php.xifrat'), str(d / 'mal.db'), 'una-altra')['ok'], 'Rust no desxifra amb una altra contrasenya')
ok(rust('xifra', str(clar), str(d / 'rust.xifrat'), 'clau-compartida')['ok'], 'Rust xifra')
ok(php_xifrat('desxifra', str(d / 'rust.xifrat'), str(d / 'de-rust.db'), 'clau-compartida') == 'ok' and (d / 'de-rust.db').read_bytes() == clar.read_bytes(),
   'PHP desxifra el que ha xifrat Rust')
shutil.rmtree(d, ignore_errors=True)

print(f"\n{'Tot correcte' if not fallades else str(len(fallades)) + ' fallades'}")
sys.exit(1 if fallades else 0)
