#!/usr/bin/env python3
"""
Compatibilitat entre la versió PHP i la de Rust: les dues han de poder obrir les mateixes dades.

 1. PHP → Rust: Compàs (PHP) s'instal·la amb dades d'exemple; Rust obri eixa base de dades, entra amb el
    mateix usuari i contrasenya, la llig i hi afig una persona i un soci.
 2. I tornada a PHP: PHP torna a obrir-la i veu el que ha fet Rust.
 3. Rust → PHP: Rust configura una entitat nova i PHP hi entra amb la contrasenya feta per Rust.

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
shutil.rmtree(d, ignore_errors=True)

print(f"\n{'Tot correcte' if not fallades else str(len(fallades)) + ' fallades'}")
sys.exit(1 if fallades else 0)
