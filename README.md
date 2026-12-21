<p align="center">
  <img src="docs/imatges/logo-compas.png" alt="Compàs" width="240">
</p>

# Compàs

[![Versió](https://img.shields.io/github/v/release/jossanmar9/compas?label=versi%C3%B3&color=1d4f9c)](../../releases/latest)
[![Llicència](https://img.shields.io/badge/llic%C3%A8ncia-AGPL--3.0--or--later-10233f)](LICENSE)
[![Windows 10 i 11](https://img.shields.io/badge/Windows-10%20%7C%2011-1d4f9c)](../../releases/latest)
[![Linux: .deb, .rpm i AppImage](https://img.shields.io/badge/Linux-.deb%20%7C%20.rpm%20%7C%20AppImage-2e7d32)](../../releases/latest)
[![macOS 11 o posterior](https://img.shields.io/badge/macOS-11%2B-6a3d9a)](../../releases/latest)
[![Android 7 o posterior](https://img.shields.io/badge/Android-.apk%20%7C%207%2B-e9551f)](../../releases/latest)
[![Proves](https://github.com/jossanmar9/compas/actions/workflows/rust.yml/badge.svg)](https://github.com/jossanmar9/compas/actions/workflows/rust.yml)

**Valencià** · [Castellano](README.es.md)

Compàs és un programa per a portar una associació: socis i quotes, remeses al banc, escola, agrupacions, loteria, caixa, junta i documents. S'instal·la en l'ordinador de l'entitat (Windows, Linux o macOS) o en un mòbil Android, funciona sense Internet i és gratuït.

[Descarrega'l](../../releases/latest) · [Web](https://jossanmar9.github.io/compas/) · [Manual](docs/manual-usuari.md) · [Privacitat](PRIVACITAT.md)

![Compàs](docs/imatges/banner-compas.png)

## Per què el vaig fer

Soc José Vicente Sanjuan. Vaig ser sis anys president de la Societat Musical de Massalfassar, i en tot eixe temps vaig trobar a faltar un programa per a portar la societat que fora senzill i que no costara diners: la majoria de les bandes van molt justes, i els programes de gestió no són barats.

No sé programar, però seguisc de prop el que passa amb la intel·ligència artificial, i vaig provar de fer amb ella el programa que m'haguera agradat tindre. Primer va ser per a societats musicals; ara també el poden fer servir clubs esportius, colles, muixerangues, colles castelleres, associacions culturals, AMPA i AFA, falles, gaiates, fogueres, comparses, penyes, federacions i qualsevol altra associació.

Hi ha unes quantes coses que he volgut des del principi:

- Les dades es queden en l'ordinador de l'entitat. No hi ha servidor, no cal crear cap compte i el programa no es connecta a Internet per a res: ni estadístiques, ni informes d'errors, ni comprovar actualitzacions.
- Ha de servir a qui porta la secretaria o la tresoreria sense saber d'informàtica. Per això a l'inici hi ha un buscador i els botons de les tasques de cada dia, i cada pantalla té la seua ajuda (<kbd>F1</kbd>).
- És gratuït i lliure (AGPL). Si un dia deixeu de fer-lo servir, les dades continuen en la vostra carpeta.
- Tot està en valencià i en castellà.

Si vos resulta útil, una estrela a GitHub ajuda que altres entitats el troben.

## Què fa

En instal·lar-lo tries el tipus d'entitat, i Compàs canvia els noms (socis, fallers, comparsistes, famílies…), els apartats que es veuen i el mes en què comença l'exercici. Tots els apartats es poden activar o desactivar després.

- **Persones i socis.** Cada persona s'apunta una vegada, encara que siga sòcia, músic i mare d'un alumne. Des de la seua fitxa es fa tot el que té a vore amb ella.
- **Quotes, rebuts i remeses.** Tarifes, rebuts per període amb descomptes, cobrament en mà o domiciliat, mandats SEPA i el fitxer per a la banca electrònica.
- **Banc.** Obris l'extracte (Norma 43 o XML) i Compàs et diu què ja està apuntat, què falta i si el saldo quadra. Els rebuts retornats es marquen amb el motiu.
- **Caixa i pressupost.** Llibre de caixa per banc i caixa, pressupost per categories al costat del que ja s'ha gastat, i gràfiques de cada any.
- **Escola.** Cursos, grups, horaris, matrícules, notes i butlletins. Serveix per a una escola de música, una escola esportiva, tallers o extraescolars.
- **Agrupacions i material.** Qui toca o juga en cada formació, el repertori de l'arxiu, instruments, uniformes i cessions amb contracte.
- **Activitats, llicències i càrrecs.** Inscripcions amb rebut, llicències federatives amb avís de caducitat, càrrecs de festa amb historial.
- **Loteria i subvencions.** Talonaris, entregues, liquidació; terminis i justificació de cada subvenció.
- **Junta, documents i comunicats.** Càrrecs, actes, certificats, estatuts i pòlisses guardats dins del programa, i llistes de correu per a enviar en còpia oculta.
- **Protecció de dades.** Consentiments i drets d'imatge, les dades d'una persona en un Excel quan les demana, i anonimitzar qui fa anys que no té relació amb l'entitat.
- **Còpies de seguretat** automàtiques, també en un USB o una carpeta sincronitzada, i xifrades si vols.
- **Per a tothom:** lletra més gran i contrast alt, un mode bàsic amb el menú més curt, el botó **Desfés** i dades d'exemple per a provar-lo abans de començar.

Compàs fa rebuts, no factures: les factures s'han de fer amb un programa de facturació que complisca Verifactu.

<details>
<summary>Què s'activa per a cada tipus d'entitat</summary>

<br>

| Tipus | Apartats propis | L'exercici comença |
|---|---|---|
| Societat musical | Escola de música, agrupacions, repertori, instruments, uniformes, loteria | Gener |
| Club esportiu | Escola esportiva, equips, llicències i revisions mèdiques, categories, equipacions | Setembre |
| Muixeranga i colla castellera | Seccions, assajos, actuacions, material i roba | Gener |
| Colla | Seccions (dolçaina i tabal, gegants…), escola, material, roba | Gener |
| Associació cultural | Tallers i cursos, grups de teatre, dansa o cor | Gener |
| AMPA / AFA | Extraescolars amb rebuts per família, comissions | Setembre |
| Falla | Càrrecs de festa, categories infantil i major, loteria | Abril |
| Gaiata | Càrrecs de festa, loteria | Abril |
| Foguera | Càrrecs de festa, loteria | Juliol |
| Comparsa | Esquadres, càrrecs de festa, vestits | Gener |
| Penya | Quotes, loteria, eixides | Gener |
| Federació | Entitats federades amb representant i quota anual | Gener |
| Altra associació | Per a qualsevol altra entitat (veïns, confraries, comissions de festes, jubilats…): els apartats bàsics, i actives els que necessites | Gener |

</details>

Tots els canvis de cada versió són al [registre de canvis](CHANGELOG.md).

## Captures

| | |
|---|---|
| ![Inici de Compàs](docs/imatges/ca/web-inici.webp) | ![Fitxa d'una persona](docs/imatges/ca/web-persona.webp) |
| **Inici:** el buscador, les tasques de cada dia i els avisos. | **Fitxa d'una persona:** les seues dades i «Què vols fer?». |
| ![Fitxers del banc](docs/imatges/ca/web-banc.webp) | ![Pressupost](docs/imatges/ca/web-pressupost.webp) |
| **Fitxers del banc:** què quadra, què falta i els rebuts retornats. | **Pressupost:** el previst i el que ja s'ha fet. |

Hi ha més captures al [manual d'usuari](docs/manual-usuari.md) i a la [web](https://jossanmar9.github.io/compas/).

## Instal·lació

Cal Windows 10 o 11, Linux de 64 bits (Ubuntu 22.04 o posterior, Debian 12, Fedora…), macOS 11 o posterior o Android 7 o posterior, i uns 30 MB de disc. No cal Internet ni instal·lar res més.

Baixa l'[última versió](../../releases/latest):

| Sistema | Fitxer | Com s'instal·la |
|---|---|---|
| **Windows** | `Compas-X.Y.Z-windows.exe` | Obri'l i segueix els passos. No demana permisos d'administrador. |
| **Debian, Ubuntu, Linux Mint…** | `compas_X.Y.Z_amd64.deb` | `sudo apt install ./compas_X.Y.Z_amd64.deb` o obri'l amb l'instal·lador de programes. |
| **Fedora, openSUSE…** | `compas-X.Y.Z.x86_64.rpm` | `sudo dnf install ./compas-X.Y.Z.x86_64.rpm` |
| **Qualsevol Linux** | `Compas-X.Y.Z-linux-x86_64.AppImage` | Sense instal·lar: fes-lo executable i obri'l. |
| **macOS** | `Compas-X.Y.Z-macos.dmg` | Obri'l i arrossega Compàs a Aplicacions. |
| **Android** (mòbil o tauleta) | `Compas-X.Y.Z-android-arm64.apk` (o `-android.apk`, per a qualsevol Android, també els vells) | Obri'l al mòbil i permet instal·lar aplicacions d'esta font. Les còpies es guarden dins de l'app: desa-ne una de tant en tant. |

Compàs encara no està signat digitalment, així que la primera vegada Windows (SmartScreen) i macOS (Gatekeeper) poden avisar. A Windows: **Més informació → Executa igualment**. A macOS: clic dret sobre Compàs → **Obri**. Els paquets es fan a GitHub Actions a partir del codi públic. Més detalls a la [guia d'instal·lació](docs/guia-installacio.md).

Per a actualitzar, instal·la la versió nova damunt: les dades es conserven.

## Si ja feies servir Compàs 2

Instal·la Compàs 3 en el mateix ordinador i obri'l. La primera vegada et dirà **«Ja feies servir Compàs en este ordinador»**: prem **Continua amb les meues dades**. Les dades (i el logotip) es copien a la versió nova; la carpeta de la versió anterior no es toca, de manera que pots tornar-hi si cal. Si les dades són en un altre ordinador, fes-ne una còpia de seguretat allí i obri-la amb **Obri una còpia…** («Ja faig servir Compàs en un altre equip») en la primera pantalla.

Després pots desinstal·lar la versió 2. Les dues versions fan servir la mateixa base de dades, però cadascuna la seua còpia: el que faces en una no es veu en l'altra.

## Primers passos

La primera vegada, Compàs demana el nom i el **tipus d'entitat** i crea el compte d'administrador. Et donarà un **codi de recuperació**: guarda'l, és l'única manera d'entrar si oblides la contrasenya.

Després, a l'inici tens els **Primers passos**, que es marquen sols a mesura que es fan:

1. Les dades de l'entitat (CIF i adreça) i el logotip.
2. Les persones: una a una o importades des d'Excel.
3. Les quotes i el compte del banc, per a fer rebuts i remeses.
4. El curs, si hi ha escola.
5. Els comptes de les altres persones que faran servir Compàs.
6. Una carpeta externa per a les còpies de seguretat.

El [manual d'usuari](docs/manual-usuari.md) explica cada procés pas a pas amb captures.

## Usuaris i permisos

Hi pot haver un compte per persona, amb tres rols:

| Què es pot fer | Administrador/a | Usuari/ària | Consultor/a |
|---|:---:|:---:|:---:|
| Persones, socis, escola, agrupacions i material | ✔ | ✔ | Consulta parcial |
| Activitats, llicències, càrrecs i entitats federades | ✔ | ✔ | — |
| Quotes, rebuts, remeses, banc, caixa, pressupost, loteria i subvencions | ✔ | ✔ | — |
| Junta, actes, documents i comunicats | ✔ | ✔ | — |
| Llistats, certificats, exportació i importació | ✔ | ✔ | — |
| Fer còpies de seguretat | ✔ | ✔ | — |
| Configuració, mòduls, dades del banc i descomptes | ✔ | — | — |
| Comptes, restaurar còpies, xifrat i protecció de dades | ✔ | — | — |

El consultor no veu imports, IBAN ni economia. Les contrasenyes es guarden amb hash, hi ha un bloqueig temporal després de cinc intents fallits i el **registre d'activitat** anota qui ha creat, modificat, eliminat o exportat cada cosa.

## Dades i còpies de seguretat

- Totes les dades són en un sol fitxer, `compas.db`, a la carpeta de dades de l'usuari: `%APPDATA%\Compas` a Windows, `~/.local/share/compas` a Linux i `~/Library/Application Support/Compas` a macOS. En Android són dins de l'app, i només se'n trauen amb una còpia de seguretat. La ruta exacta ix a Llistes i opcions → Configuració.
- Compàs no obri cap port ni es connecta a Internet: no envia estadístiques, informes d'errors ni comprovacions d'actualitzacions. Vegeu la [declaració de privacitat](PRIVACITAT.md).
- Còpies automàtiques el primer cop de cada dia i en tancar si hi ha hagut canvis, amb rotació (una setmana sencera, una per setmana de l'últim mes i una per mes de l'últim any).
- Carpeta externa (un USB o una carpeta sincronitzada) i xifrat amb contrasenya, perquè un USB perdut no expose dades de menors.
- Restaurar una còpia és un clic, i abans es guarda una còpia del que hi havia.
- Els documents de l'entitat es guarden dins de `compas.db`, de manera que entren en les còpies.

> Les dades contenen informació personal, també de menors. L'entitat és la responsable de tractar-les d'acord amb la normativa de protecció de dades.

## Documentació

| Document | Valencià | Castellano |
|---|---|---|
| Manual d'usuari, pas a pas amb captures | [Manual](docs/manual-usuari.md) | [Manual](docs/manual-usuario.md) |
| Manual d'administració: configuració, comptes, còpies, protecció de dades i actualitzacions | [Manual](docs/manual-administracio.md) | [Manual](docs/manual-administracion.md) |
| Guia d'instal·lació | [Guia](docs/guia-installacio.md) | [Guía](docs/guia-instalacion.md) |
| Declaració de privacitat | [Privacitat](PRIVACITAT.md) | [Privacidad](PRIVACITAT.md#privacidad-de-compàs) |
| Arquitectura i detalls tècnics | [Arquitectura](docs/arquitectura.md) | [Arquitectura](docs/arquitectura.es.md) |
| Registre de canvis | [CHANGELOG](CHANGELOG.md) | Resum en castellà a cada versió |

Cada versió publicada porta els manuals en PDF.

## Per a desenvolupar

Compàs 3 està fet en Rust (el nucli, amb SQLite) i Svelte (la interfície), dins d'una finestra de Tauri. El codi és a la carpeta [`rust/`](rust/). La versió 2 (PHP) està arxivada en la branca [`versio-2`](../../tree/versio-2).

```
cd rust/ui && npm ci && npm run build        # la interfície
cd .. && cargo run -p compas-app             # l'app
cargo test -p compas-core                    # les proves del nucli
```

Més detalls a [arquitectura](docs/arquitectura.md) i a la [guia de contribució](CONTRIBUTING.md).

### Publicar una versió

1. Canvia el número a `rust/Cargo.toml`, `rust/app/tauri.conf.json` i `rust/ui/package.json`.
2. Al [CHANGELOG](CHANGELOG.md), afig l'apartat de la versió a dalt, per exemple `## [3.0.1] - 2027-01-15`.
3. Puja els canvis i, després, l'etiqueta:
   ```
   git pull
   git tag v3.0.1
   git push origin v3.0.1
   ```
4. GitHub Actions (`publica.yml`) passa les proves, fa els paquets per a Windows, Linux, macOS i Android i els manuals en PDF, i ho publica en una *release* amb les notes del CHANGELOG. La web s'actualitza sola.

## Col·laborar

Consulta la [guia de contribució](CONTRIBUTING.md). Si has trobat una possible vulnerabilitat, comunica-la en privat seguint la [política de seguretat](SECURITY.md).

Per a avisar d'una errada o proposar alguna cosa, obri una [incidència](../../issues/new/choose) o escriu a compas.lliure@gmail.com. No poses dades reals de persones en el text ni en les captures.

## Autoria i ús d'intel·ligència artificial

Compàs l'he fet jo, José Vicente Sanjuan, amb l'ajuda de Claude, una intel·ligència artificial d'Anthropic. Claude ha escrit bona part del codi i de la documentació; jo he decidit què havia de fer el programa, l'he provat i el mantinc.

## Avís de responsabilitat

Compàs és programari lliure i es distribueix tal com és, sense cap garantia (llicència AGPL-3.0). L'autor no es fa responsable de la pèrdua de dades ni de cap altre dany, directe o indirecte, que puga derivar-se de l'ús del programa, d'una errada, d'una actualització o d'una configuració incorrecta. Cada entitat és responsable de les seues dades i de fer-ne còpies de seguretat periòdiques en un lloc extern.

En la configuració inicial, Compàs demana acceptar este avís.

## Llicència

Copyright © 2026 José Vicente Sanjuan.

Compàs és programari lliure distribuït sota la llicència **GNU Affero General Public License v3 o posterior (AGPL-3.0-or-later)**. El pots utilitzar, estudiar, modificar i redistribuir d'acord amb els termes de la llicència. El text vàlid és l'original en anglés ([LICENSE](LICENSE)); en [LLICENCIA.md](LLICENCIA.md) n'hi ha un resum orientatiu en valencià i castellà.

Si es modifica Compàs i s'ofereix als usuaris a través d'una xarxa, la llicència AGPL exigeix que estos usuaris tinguen accés al codi font de la versió modificada.

Compàs inclou [SQLite](https://www.sqlite.org/copyright.html) (domini públic), [Tauri](https://tauri.app) (MIT o Apache-2.0), [Svelte](https://svelte.dev) (MIT) i la lletra [Atkinson Hyperlegible Next](https://www.brailleinstitute.org/freefont/) (SIL Open Font License), entre altres biblioteques lliures.
