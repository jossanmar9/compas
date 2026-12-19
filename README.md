<p align="center">
  <img src="docs/imatges/logo-compas.png" alt="Compàs: Gestió lliure per a associacions" width="280">
</p>

<h1 align="center">Compàs</h1>

<p align="center"><strong>Gestió lliure per a associacions</strong></p>

<p align="center">
  Persones, socis, quotes, remeses, escola, agrupacions, loteria, caixa, pressupost i junta<br>
  en un sol programa, a l'ordinador de l'entitat, sense núvol ni subscripcions.
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/jossanmar9/compas?label=versi%C3%B3&color=1f5aa6" alt="Última versió"></a>
  <a href="https://github.com/jossanmar9/compas/actions/workflows/rust.yml"><img src="https://github.com/jossanmar9/compas/actions/workflows/rust.yml/badge.svg" alt="Proves"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/llic%C3%A8ncia-AGPL--3.0--or--later-14284b" alt="Llicència AGPL-3.0-or-later"></a>
  <img src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android-e8a33d" alt="Windows, Linux, macOS i Android">
  <img src="https://img.shields.io/badge/SQLite-local-003B57" alt="SQLite">
</p>

<p align="center"><strong>Valencià</strong> · <a href="README.es.md">Castellano</a></p>

<p align="center">
  <strong>🖥️ Windows, Linux i macOS · 🔒 Dades locals · 🌐 Sense Internet · 💶 Sense subscripcions · 🆓 Programari lliure</strong>
</p>

<p align="center">
  <a href="../../releases/latest"><strong>⬇️ Descarregar Compàs</strong></a>
  &nbsp;·&nbsp;
  <a href="https://jossanmar9.github.io/compas/"><strong>🌐 Web</strong></a>
  &nbsp;·&nbsp;
  <a href="docs/manual-usuari.md"><strong>📖 Manual</strong></a>
  &nbsp;·&nbsp;
  <a href="PRIVACITAT.md"><strong>🔒 Privacitat</strong></a>
</p>

![Compàs: gestió lliure per a associacions](docs/imatges/banner-compas.png)

Compàs és un programa per a gestionar una associació des d'un ordinador amb **Windows, Linux o macOS**. Està pensat perquè qui porta la secretaria o la tresoreria d'una entitat el puga fer servir sense saber d'informàtica: a l'inici hi ha un buscador, els botons de les tasques de cada dia i una llista de primers passos, i cada pantalla té la seua ajuda.

Serveix per a **societats musicals, clubs esportius, colles, muixerangues, colles castelleres, associacions culturals, AMPA/AFA, falles, gaiates, fogueres, comparses, penyes i federacions**. En instal·lar-lo tries el tipus d'entitat i Compàs s'hi adapta: els noms, els apartats i quan comença l'exercici.

> 🔒 **Les dades són de l'associació.** Compàs no té servidor, no obliga a crear cap compte, no té telemetria ni publicitat i no envia res fora de l'ordinador. Ni tan sols es connecta a Internet.

**Un projecte de José Vicente Sanjuan.** Si Compàs et resulta útil, una ⭐ **estrela a GitHub** ajuda que altres associacions el troben.

## Contingut

- [Novetats de la versió 3](#novetats-de-la-versió-3)
- [Per a quines entitats](#per-a-quines-entitats)
- [Què pots gestionar](#què-pots-gestionar)
- [Per què sense núvol](#per-què-sense-núvol)
- [Captures](#captures)
- [Instal·lació](#installació)
- [Si ja feies servir Compàs 2](#si-ja-feies-servir-compàs-2)
- [Primers passos](#primers-passos)
- [Usuaris i permisos](#usuaris-i-permisos)
- [Dades i còpies de seguretat](#dades-i-còpies-de-seguretat)
- [Documentació](#documentació)
- [Per a desenvolupar](#per-a-desenvolupar)
- [Col·laborar](#collaborar)
- [Autoria i ús d'intel·ligència artificial](#autoria-i-ús-dintelligència-artificial)
- [Avís de responsabilitat](#avís-de-responsabilitat)
- [Llicència](#llicència)

## Novetats de la versió 3

Compàs 3 és el mateix programa fet de nou: més ràpid, més fàcil i amb una finestra pròpia en Windows, Linux i macOS (ja no cal PHP ni cap servidor). Les dades són les mateixes i es passen soles.

- **Més fàcil d'usar:** menú curt organitzat per tasques, **cerca general** des de qualsevol pantalla (<kbd>Ctrl</kbd>+<kbd>K</kbd>), botó **Arrere**, **ajuda de cada pantalla** (<kbd>F1</kbd>), **primers passos** a l'inici i la **fitxa de cada persona** amb «Què vols fer?» (fer-la sòcia, cedir-li un instrument, fer-li un rebut…).
- **Fitxers del banc:** obri l'extracte del compte (Norma 43 o XML) i Compàs et diu què ja està apuntat, què falta (i ho afig) i si el saldo quadra. Els **rebuts retornats** es reconeixen sols i es marquen amb el motiu.
- **Pressupost** de l'any per categories, al costat del que de veres s'ha ingressat i gastat.
- **Gràfiques** de l'evolució de socis, alumnes i músics i dels ingressos i despeses de cada any.
- **Protecció de dades:** exportar totes les dades d'una persona i anonimitzar les que fa anys que no tenen relació amb l'entitat.
- **Loteria:** l'última entrega de paperets es pot desfer.
- Tots els avisos, també els dels formularis, en valencià o castellà.

Tots els canvis, al [registre de canvis](CHANGELOG.md).

## Per a quines entitats

| Tipus | Com s'hi diu | Apartats que s'activen | Exercici |
|---|---|---|---|
| **Societat musical** | Socis, alumnat, agrupacions, músics | Escola de música amb notes i butlletins, agrupacions, repertori, instruments, uniformes, loteria | Gener |
| **Club esportiu** | Socis, esportistes, entrenadors, equips, jugadors | Escola esportiva, equips, llicències i revisions mèdiques, categories (prebenjamí… veterà), material i equipacions | Setembre (temporada) |
| **Muixeranga** | Membres, seccions | Assajos, actuacions, activitats, material i roba | Gener |
| **Colla castellera** | Membres, seccions | Assajos, actuacions, activitats, material i roba | Gener |
| **Colla** | Membres de la colla, seccions | Seccions (dolçaina i tabal, gegants…), escola de la colla, material, roba | Gener |
| **Associació cultural** | Socis, participants, tallers, grups | Tallers i cursos, grups (teatre, dansa, cor…), material | Gener |
| **AMPA / AFA** | Famílies associades, alumnat, monitors, comissions | Activitats extraescolars, comissions, roba | Setembre (curs) |
| **Falla** | Fallers i falleres | Càrrecs de festa (Fallera Major…), categories infantil i major, loteria, roba | Abril |
| **Gaiata** | Membres de la comissió | Càrrecs de festa (Madrina…), loteria, roba | Abril |
| **Foguera** | Foguerers i foguereres | Càrrecs de festa (Bellesa…), loteria, roba | Juliol |
| **Comparsa** | Comparsistes, esquadres | Esquadres, càrrecs de festa (capitania…), vestits | Gener |
| **Penya** | Socis | Quotes, loteria, activitats i eixides | Gener |
| **Federació** | Entitats federades | Cens d'entitats amb representant i quota anual | Gener |

Tots els tipus tenen persones, socis, quotes i rebuts, remeses, activitats amb inscripcions, caixa i pressupost, junta i actes, documents, comunicats i llistats. Cada entitat pot activar o desactivar qualsevol apartat, canviar el mes en què comença l'exercici i canviar de tipus quan vulga (Llistes i opcions → Configuració): les dades no es toquen.

## Què pots gestionar

| | |
|---|---|
| 👥 **Persones i socis** | Una fitxa per persona amb tot el que té a vore amb l'entitat. Socis amb número únic, tipus, altes i baixes, categories i drets d'imatge. |
| 💳 **Quotes i rebuts** | Tarifes, rebuts per període, descomptes, cobrament en mà, domiciliacions i remeses SEPA. |
| 🏦 **Banc** | Extractes en Norma 43 o XML: quadrar el compte, apuntar el que falta i marcar els rebuts retornats. |
| 💰 **Economia** | Llibre de caixa, pressupost, loteria, subvencions i gràfiques per any. |
| 🎓 **Escola i cursos** | Cursos, grups, horaris, matrícules, notes i butlletins (de música, esportiva, de tallers o extraescolars). |
| 🎺 **Agrupacions** | Banda, equips o seccions amb els membres, fulls d'assistència i el catàleg del repertori. |
| 👕 **Material** | Instruments, material i uniformes, amb cessions i contracte per a signar. |
| 📅 **Activitats** | Eixides, sopars, competicions o tallers amb inscripcions i rebuts. |
| 🏛️ **Junta i actes** | Càrrecs, historial, convocatòries, actes i certificats. |
| 📊 **Llistats i certificats** | Per a imprimir, guardar en PDF o exportar a Excel o CSV. |
| 🔒 **Protecció de dades** | Consentiments, registre d'activitats de tractament, exportar les dades d'una persona i anonimitzar. |
| 💾 **Còpies de seguretat** | Automàtiques, en una carpeta externa i, si vols, xifrades. |

<details>
<summary><strong>Vore totes les funcionalitats</strong></summary>

<br>

| Mòdul | Què fa |
|---|---|
| **Fàcil d'usar** | Inici amb «Què busques?» i les tasques de cada dia. Cerca general des de qualsevol pantalla (<kbd>Ctrl</kbd>+<kbd>K</kbd> o <kbd>/</kbd>): persones, socis, alumnes, rebuts, obres, instruments, activitats, documents… Botó Arrere i camí de cada fitxa. Ajuda de cada pantalla (<kbd>F1</kbd>). Primers passos per a deixar-lo a punt. Es pot fer servir amb el teclat i amb lectors de pantalla, en mode clar i fosc. |
| **Persones** | Registre únic: cada persona s'apunta una vegada i pot ser sòcia, membre d'un grup, alumna, professora i tutora alhora. Des de la seua fitxa es fa tot: «Què vols fer?» porta a cada acció ja amb la persona triada. Quan un menor fa 18 anys sense DNI o telèfon, s'avisa. |
| **Drets d'imatge** | Qui autoritza fotos i vídeos i quan ho va signar, fulls de consentiment per a imprimir i llistat de qui pot eixir. |
| **Socis** | Número únic que no es torna a donar, tipus de soci propis, altes i baixes, full d'alta, etiquetes i antiguitat per a les insígnies. |
| **Categories d'edat** | Les defineix cada entitat; la de cada persona es calcula sola. |
| **Activitats** | Data, lloc, preu i places; inscripcions, llista per a imprimir i un rebut per inscripció. |
| **Llicències** | Llicències federatives per temporada, amb caducitat i revisió mèdica, i avís abans que caduquen. |
| **Càrrecs de festa** | Fallera Major, Bellesa, Madrina, capitania… de cada exercici, amb historial i certificat. |
| **Entitats federades** | Per a federacions: CIF, representant i quota anual cobrada amb rebuts. |
| **Escola** | Cursos i avaluacions, assignatures, aules, professorat, grups amb horari, matrícules, NIA i tutors. Alta d'alumne amb la família i els grups en una sola pantalla. Assistent per a passar al curs següent. |
| **Notes i butlletins** | Les notes de cada grup i avaluació, i butlletins en A4 amb el logotip. |
| **Agrupacions** | Membres amb instrument, posició o tasca; fulls d'assistència en Excel. |
| **Repertori** | Catàleg de l'arxiu musical: títol, tipus, autoria, agrupacions, número d'arxiu, ubicació i estat. Cerca, filtres, impressió, CSV i importació. |
| **Instruments i material** | Inventari, manteniments i cessions amb avís de devolucions vençudes; contracte de cessió amb les dades del tutor si és menor. |
| **Uniformes** | Per talla: compres, vendes, préstecs i existències. |
| **Quotes i rebuts** | Tarifes de soci, matrícula i classes; rebuts per període amb descomptes de soci, de germans i propis; cobrament en efectiu, transferència o domiciliació; qui deu diners. |
| **Remeses** | Mandats SEPA amb l'IBAN validat i ordre de domiciliació per a signar; fitxer XML (pain.008) per a la banca electrònica. |
| **Fitxers del banc** | Extracte en Norma 43 o camt.053: cada moviment es busca en el llibre de caixa; els que falten s'afigen triant la categoria i es compara el saldo. Avisos de devolucions (camt.054, pain.002 o el mateix extracte): els rebuts retornats es marquen d'una vegada amb el motiu. |
| **Loteria** | Talonaris, entregues de paperets (es poden desfer), participacions per a imprimir, liquidació i resum: el que hi ha a la caixa i el que cal pagar a l'administració. |
| **Llibre de caixa** | Ingressos i despeses per banc i caixa, amb saldo. Rebuts, remeses, loteria i subvencions hi entren sols. Resum per categories i CSV. |
| **Pressupost** | El previst de cada categoria, el que ja s'ha fet i com va, amb la proposta a partir de l'any anterior. |
| **Gràfiques** | Socis, alumnes i músics de cada any i ingressos i despeses, amb la taula de xifres. |
| **Subvencions** | Organisme, estat, terminis i imports; requisits per a justificar, cobraments i despeses imputades, relació de despeses i còpia per a l'any següent. |
| **Junta i actes** | Càrrecs amb historial, avís de renovació, convocatòries, actes i certificats d'acords. |
| **Documents** | Estatuts, actes, pòlisses, contractes… guardats dins de Compàs, amb avís de caducitat. Registre d'activitats de tractament (RGPD). |
| **Professorat** | Certificat de delictes de naturalesa sexual, amb avís si en falta. |
| **Comunicats** | Llistes de correu per a copiar en CCO i registre del que s'ha enviat. Compàs no envia res. |
| **Llistats i certificats** | Alumnes per grup amb els telèfons dels tutors, socis per número, músics per instrument, categories, llicències, dades per a la memòria. Certificats amb el logotip. PDF, Excel o CSV. |
| **Importació** | Persones, socis, alumnat i repertori des d'Excel, LibreOffice o CSV, amb revisió i sense duplicar. |
| **Protecció de dades** | Exportar totes les dades d'una persona en Excel i anonimitzar les que fa anys que no tenen relació, conservant la comptabilitat. |
| **Administració** | Comptes amb tres rols, configuració i logotip, mòduls i avisos, registre d'activitat i còpies de seguretat. |

Tot el programa està en **valencià i castellà**.

Compàs fa **rebuts**, no factures: les factures han de complir el reglament dels sistemes de facturació (Verifactu) i s'han de fer amb un programa preparat per a això.

</details>

## Per què sense núvol

| | Compàs | Plataformes en línia |
|---|---|---|
| On són les dades | A l'ordinador de l'entitat | Al servidor de l'empresa |
| Qui les pot vore | Només qui fa servir l'ordinador | L'empresa i els seus proveïdors |
| Recollida de dades i analítica | Cap | Habitual |
| Funciona sense Internet | Sí | No |
| Cost | Gratuït i lliure (AGPL) | Subscripció |
| Si el projecte desapareix | El programa i les dades continuen | Depens que el servei continue |

Les plataformes en línia tenen avantatges reals (una app per als socis, pagar amb targeta, accés des de qualsevol lloc), però les dades de socis, famílies i menors passen a mans d'un tercer. Compàs tria l'altre camí: els extractes del banc, les remeses i els correus es preparen a l'ordinador i els envieu vosaltres.

## Captures

| | |
|---|---|
| ![Inici de Compàs](docs/imatges/ca/web-inici.webp) | ![Fitxa d'una persona](docs/imatges/ca/web-persona.webp) |
| **Inici:** el buscador, les tasques de cada dia i els avisos. | **Fitxa d'una persona:** les seues dades i «Què vols fer?». |
| ![Fitxers del banc](docs/imatges/ca/web-banc.webp) | ![Pressupost](docs/imatges/ca/web-pressupost.webp) |
| **Fitxers del banc:** què quadra, què falta i els rebuts retornats. | **Pressupost:** el previst i el que ja s'ha fet. |

Hi ha més captures, pas a pas, al [manual d'usuari](docs/manual-usuari.md) i a la [web](https://jossanmar9.github.io/compas/).

## Instal·lació

**Requisits:** Windows 10 o 11, Linux de 64 bits (Ubuntu 22.04 o posterior, Debian 12, Fedora…), macOS 11 o posterior o Android 7 o posterior, i uns 30 MB de disc. No cal Internet ni instal·lar res més.

Baixa l'[última versió](../../releases/latest):

| Sistema | Fitxer | Com s'instal·la |
|---|---|---|
| **Windows** | `Compas-X.Y.Z-windows.exe` | Obri'l i segueix els passos. No demana permisos d'administrador. |
| **Debian, Ubuntu, Linux Mint…** | `compas_X.Y.Z_amd64.deb` | `sudo apt install ./compas_X.Y.Z_amd64.deb` o obri'l amb l'instal·lador de programes. |
| **Fedora, openSUSE…** | `compas-X.Y.Z.x86_64.rpm` | `sudo dnf install ./compas-X.Y.Z.x86_64.rpm` |
| **Qualsevol Linux** | `Compas-X.Y.Z-linux-x86_64.AppImage` | Sense instal·lar: fes-lo executable i obri'l. |
| **macOS** | `Compas-X.Y.Z-macos.dmg` | Obri'l i arrossega Compàs a Aplicacions. |
| **Android** (mòbil o tauleta) | `Compas-X.Y.Z-android.apk` | Obri'l al mòbil i permet instal·lar aplicacions d'esta font. Les còpies es guarden dins de l'app: desa-ne una de tant en tant. |

Compàs **encara no està signat digitalment**, així que la primera vegada Windows (SmartScreen) i macOS (Gatekeeper) poden avisar. A Windows: **Més informació → Executa igualment**. A macOS: clic dret sobre Compàs → **Obri**. El codi és públic i els paquets es fan automàticament a GitHub Actions. Més detalls a la [guia d'instal·lació](docs/guia-installacio.md).

**Actualitzar:** instal·la la versió nova damunt; les dades es conserven.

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

- Totes les dades són en un sol fitxer, `compas.db`, a la carpeta de dades de l'usuari: `%APPDATA%\io.github.jossanmar9.compas` a Windows, `~/.local/share/io.github.jossanmar9.compas` a Linux i `~/Library/Application Support/io.github.jossanmar9.compas` a macOS. La ruta exacta ix a Llistes i opcions → Configuració.
- Compàs **no obri cap port ni es connecta a Internet**: no envia estadístiques, informes d'errors ni comprovacions d'actualitzacions. Vegeu la [declaració de privacitat](PRIVACITAT.md).
- **Còpies automàtiques** el primer cop de cada dia i en tancar si hi ha hagut canvis, amb rotació (una setmana sencera, una per setmana de l'últim mes i una per mes de l'últim any).
- **Carpeta externa** (un USB o una carpeta sincronitzada) i **xifrat** amb contrasenya, perquè un USB perdut no expose dades de menors.
- **Restaurar** una còpia és un clic, i abans es guarda una còpia del que hi havia.
- Els **documents** de l'entitat es guarden dins de `compas.db`, de manera que entren en les còpies.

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

Compàs 3 està fet en **Rust** (el nucli, amb SQLite) i **Svelte** (la interfície), dins d'una finestra de **Tauri**. El codi és a la carpeta [`rust/`](rust/); la versió 2 (PHP) es conserva a `app/`, `src/` i `launcher/` com a referència i per a les proves de compatibilitat de dades.

```
cd rust/ui && npm ci && npm run build        # la interfície
cd .. && cargo run -p compas-app             # l'app
cargo test -p compas-core                    # les proves del nucli
python3 rust/proves/compatibilitat.py        # (des de l'arrel) les dades són les mateixes que les de la versió 2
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
4. GitHub Actions (`publica.yml`) passa les proves, fa els paquets per a Windows, Linux i macOS i els manuals en PDF, i ho publica en una *release* amb les notes del CHANGELOG. La web s'actualitza sola.

## Col·laborar

Consulta la [guia de contribució](CONTRIBUTING.md). Si has trobat una possible vulnerabilitat, comunica-la **en privat** seguint la [política de seguretat](SECURITY.md).

Has trobat una errada o tens una proposta? Obri una [incidència](../../issues/new/choose): un formulari et guia pas a pas. No poses dades reals de persones en el text ni en les captures.

## Autoria i ús d'intel·ligència artificial

Compàs és un projecte de **José Vicente Sanjuan**, que n'ha definit les funcions, n'ha revisat el funcionament i el manté.

Este projecte s'ha desenvolupat amb l'ajuda d'una intel·ligència artificial (Claude, d'Anthropic), que ha generat bona part del codi i de la documentació a partir de les especificacions i les revisions del projecte.

## Avís de responsabilitat

Compàs és programari lliure i es distribueix tal com és, sense cap garantia (llicència AGPL-3.0). L'autor no es fa responsable de la pèrdua de dades ni de cap altre dany, directe o indirecte, que puga derivar-se de l'ús del programa, d'una errada, d'una actualització o d'una configuració incorrecta. Cada entitat és responsable de les seues dades i de fer-ne còpies de seguretat periòdiques en un lloc extern.

En la configuració inicial, Compàs demana acceptar este avís.

## Llicència

Copyright © 2026 José Vicente Sanjuan.

Compàs és programari lliure distribuït sota la llicència **GNU Affero General Public License v3 o posterior (AGPL-3.0-or-later)**. El pots utilitzar, estudiar, modificar i redistribuir d'acord amb els termes de la llicència. El text vàlid és l'original en anglés ([LICENSE](LICENSE)); en [LLICENCIA.md](LLICENCIA.md) n'hi ha un resum orientatiu en valencià i castellà.

Si es modifica Compàs i s'ofereix als usuaris a través d'una xarxa, la llicència AGPL exigeix que estos usuaris tinguen accés al codi font de la versió modificada.

Compàs inclou [SQLite](https://www.sqlite.org/copyright.html) (domini públic), [Tauri](https://tauri.app) (MIT o Apache-2.0), [Svelte](https://svelte.dev) (MIT) i la lletra [Atkinson Hyperlegible Next](https://www.brailleinstitute.org/freefont/) (SIL Open Font License), entre altres biblioteques lliures.
