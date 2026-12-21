#!/usr/bin/env python3
"""Prepara el manifest de winget (el gestor de paquets de Windows) per a una versió publicada de Compàs.
Ús: python3 eines/winget/fes-manifest.py 3.2.0   (sense versió: la de rust/Cargo.toml)
Fa la carpeta eines/winget/manifests/j/jossanmar9/Compas/<versió>/ amb els tres fitxers que demana winget-pkgs.
L'empremta (SHA-256) de l'instal·lador la llig de GitHub (cal «gh»); també es pot passar: COMPAS_SHA256=...
Les instruccions per a enviar-lo són a eines/winget/LLEGIX.md.
Copyright (C) 2026 José Vicente Sanjuan. SPDX-License-Identifier: AGPL-3.0-or-later
"""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ARREL = Path(__file__).resolve().parents[2]
REPO = 'jossanmar9/compas'
ID = 'jossanmar9.Compas'
ESQUEMA = '1.9.0'


def main():
    v = sys.argv[1] if len(sys.argv) > 1 else re.search(r'^version = "([^"]+)"', (ARREL / 'rust' / 'Cargo.toml').read_text(), re.M).group(1)
    v = v.removeprefix('v')
    fitxer = f'Compas-{v}-windows.exe'
    url = f'https://github.com/{REPO}/releases/download/v{v}/{fitxer}'
    sha, data = os.environ.get('COMPAS_SHA256'), ''
    if not sha:
        data = subprocess.check_output(['gh', 'api', f'repos/{REPO}/releases/tags/v{v}', '--jq', '.published_at[0:10]'], text=True).strip()
        actius = json.loads(subprocess.check_output(['gh', 'api', f'repos/{REPO}/releases/tags/v{v}', '--jq', '.assets']))
        actiu = next((a for a in actius if a['name'] == fitxer), None)
        if not actiu or not (actiu.get('digest') or '').startswith('sha256:'):
            sys.exit(f'No trobe {fitxer} (o la seua empremta) a la versió v{v} de GitHub')
        sha = actiu['digest'].removeprefix('sha256:')
    eixida = ARREL / 'eines' / 'winget' / 'manifests' / 'j' / 'jossanmar9' / 'Compas' / v
    eixida.mkdir(parents=True, exist_ok=True)
    cap = lambda tipus: f'# yaml-language-server: $schema=https://aka.ms/winget-manifest.{tipus}.{ESQUEMA}.schema.json\n\n'  # noqa: E731
    (eixida / f'{ID}.yaml').write_text(cap('version') + f'''PackageIdentifier: {ID}
PackageVersion: {v}
DefaultLocale: ca-ES
ManifestType: version
ManifestVersion: {ESQUEMA}
''')
    (eixida / f'{ID}.installer.yaml').write_text(cap('installer') + f'''PackageIdentifier: {ID}
PackageVersion: {v}
InstallerType: nullsoft
Scope: user
InstallModes:
- interactive
- silent
UpgradeBehavior: install
{f'ReleaseDate: {data}' + chr(10) if data else ''}Installers:
- Architecture: x64
  InstallerUrl: {url}
  InstallerSha256: {sha.upper()}
ManifestType: installer
ManifestVersion: {ESQUEMA}
''')
    comu = f'''PackageIdentifier: {ID}
PackageVersion: {v}
Publisher: José Vicente Sanjuan
PublisherUrl: https://github.com/jossanmar9
PublisherSupportUrl: https://github.com/{REPO}/issues
PackageName: Compàs
PackageUrl: https://jossanmar9.github.io/compas/
License: AGPL-3.0-or-later
LicenseUrl: https://github.com/{REPO}/blob/main/LICENSE
Copyright: Copyright (C) 2026 José Vicente Sanjuan
ReleaseNotesUrl: https://github.com/{REPO}/releases/tag/v{v}
Tags:
- associacions
- asociaciones
- socis
- socios
- sepa
- nonprofit
- offline
'''
    (eixida / f'{ID}.locale.ca-ES.yaml').write_text(cap('defaultLocale') + comu + '''ShortDescription: Gestió lliure per a associacions, sense núvol.
Description: |-
  Programa lliure i gratuït per a portar una associació: persones i socis, quotes i rebuts amb remeses SEPA,
  escola, llibre de caixa, junta i documents. Les dades es queden a l'ordinador de l'entitat.
  En valencià i castellà.
Moniker: compas
ManifestType: defaultLocale
ManifestVersion: ''' + ESQUEMA + '\n')
    (eixida / f'{ID}.locale.es-ES.yaml').write_text(cap('locale') + comu + '''ShortDescription: Gestión libre para asociaciones, sin nube.
Description: |-
  Programa libre y gratuito para llevar una asociación: personas y socios, cuotas y recibos con remesas SEPA,
  escuela, libro de caja, junta y documentos. Los datos se quedan en el ordenador de la entidad.
  En valenciano y castellano.
ManifestType: locale
ManifestVersion: ''' + ESQUEMA + '\n')
    print(f'Manifest de winget per a la versió {v} a {eixida.relative_to(ARREL)}')


if __name__ == '__main__':
    main()
