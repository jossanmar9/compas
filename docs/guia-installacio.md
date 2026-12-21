# Guia d'instal·lació de Compàs

Versió 3

Compàs és un programa d'escriptori: s'instal·la en un ordinador i les dades es queden en eixe ordinador. No cal Internet, ni servidor, ni instal·lar res més.

## Requisits

- **Windows 10 o 11.**
- **Linux de 64 bits** amb un escriptori: Ubuntu 22.04 o posterior, Debian 12, Linux Mint 21, Fedora 38 o semblants.
- **macOS 11 (Big Sur) o posterior**, en Mac amb Intel o Apple Silicon.
- **Android 7 o posterior**, en un mòbil o una tauleta.
- Uns 30 MB de disc per al programa, més el que ocupen les dades i les còpies.

## Baixar Compàs

Baixa l'[última versió](https://github.com/jossanmar9/compas/releases/latest). Tria el fitxer del teu sistema:

| Sistema | Fitxer |
|---|---|
| Windows | `Compas-X.Y.Z-windows.exe` |
| Debian, Ubuntu, Linux Mint… | `compas_X.Y.Z_amd64.deb` |
| Fedora, openSUSE… | `compas-X.Y.Z.x86_64.rpm` |
| Qualsevol Linux, sense instal·lar | `Compas-X.Y.Z-linux-x86_64.AppImage` |
| macOS | `Compas-X.Y.Z-macos.dmg` |
| Android | `Compas-X.Y.Z-android-arm64.apk` (la majoria de mòbils) o `Compas-X.Y.Z-android.apk` (qualsevol, també els vells) |

## Windows

1. Obri `Compas-X.Y.Z-windows.exe`.
2. Segueix els passos. No demana permisos d'administrador: s'instal·la per a l'usuari i crea l'accés al menú Inici i a l'escriptori.
3. Obri **Compàs**.

### Si Windows avisa

Compàs encara no està signat digitalment, així que la primera vegada **Windows SmartScreen** pot dir «Windows ha protegit el vostre ordinador». Prem **Més informació** i després **Executa igualment**. Només ho demana la primera vegada.

En alguns ordinadors amb Windows 11 el **Control intel·ligent d'aplicacions** pot bloquejar programes no signats sense deixar-los obrir. Si et passa, a **Configuració → Privadesa i seguretat → Seguretat de Windows → Control d'aplicacions i navegadors → Configuració del Control intel·ligent d'aplicacions** pots posar-lo en **Desactivat**. Fes-ho només si confies en el programa: el codi de Compàs és públic i els paquets es fan automàticament a GitHub a partir d'eixe codi.

La finestra de Compàs fa servir el component **WebView2**, que ja porten Windows 10 i 11. Si en un ordinador antic no hi és, l'instal·lador el baixa (cal Internet només eixa vegada).

## Linux

### Debian, Ubuntu, Linux Mint i semblants (.deb)

Fes doble clic en el fitxer `.deb` i instal·la'l amb l'instal·lador de programes, o en un terminal:

```
sudo apt install ./compas_X.Y.Z_amd64.deb
```

Compàs ix al menú d'aplicacions.

### Fedora, openSUSE i semblants (.rpm)

```
sudo dnf install ./compas-X.Y.Z.x86_64.rpm
```

### Qualsevol Linux, sense instal·lar (AppImage)

1. Fes el fitxer executable: botó dret → **Propietats → Permisos → Permet executar el fitxer com un programa**, o en un terminal `chmod +x Compas-X.Y.Z-linux-x86_64.AppImage`.
2. Obri'l amb doble clic.

L'AppImage necessita les biblioteques WebKitGTK 4.1 i GTK 3, que porten la majoria d'escriptoris moderns.

## macOS

1. Obri `Compas-X.Y.Z-macos.dmg`.
2. Arrossega **Compàs** a la carpeta **Aplicacions**.
3. La primera vegada, com que no està signat, macOS pot dir que no el pot obrir. Fes **clic dret** (o Control + clic) sobre Compàs a Aplicacions i tria **Obri**; després, **Obri** una altra vegada. Si encara no et deixa, ves a **Configuració del Sistema → Privadesa i seguretat** i, a baix, prem **Obri igualment** al costat de Compàs.

## Android

1. Al mòbil o la tauleta, baixa `Compas-X.Y.Z-android-arm64.apk` de la pàgina de versions i obri'l. Si el mòbil diu que l'aplicació no és compatible (passa amb alguns de molt vells), baixa `Compas-X.Y.Z-android.apk`, que va en tots.
2. Android demanarà permís per a instal·lar aplicacions des del navegador o des de l'aplicació de fitxers: prem **Configuració**, activa **Permet d'esta font** i torna arrere.
3. Prem **Instal·la**. Si Google Play Protect diu que no coneix l'aplicació, prem **Més detalls → Instal·la igualment**: Compàs no està a Google Play.

En el mòbil, Compàs és el mateix programa, amb el menú en el botó **Menú** de dalt. Algunes coses canvien:

- **Les còpies de seguretat** es guarden dins de l'app i no hi ha carpeta externa. De tant en tant, ves a **Llistes i opcions → Còpies de seguretat → Desa una còpia en…** i guarda-la en Drive, en l'ordinador o on vulgues. Si es perd el mòbil, és l'única manera de recuperar les dades.
- **Imprimir** obri el servei d'impressió d'Android, que també permet **guardar en PDF**.
- **Els documents** de l'entitat es desen on tries, en lloc d'obrir-se directament.
- **Els fitxers** (una còpia, un Excel per a importar, un extracte del banc) es trien amb el selector d'Android: poden estar al mòbil, en Drive o en altres llocs.

Per a passar les dades de l'ordinador al mòbil (o al revés), fes una còpia amb **Desa una còpia en…** i, en l'altre, obri-la amb **Obri una còpia…** la primera vegada o amb **Restaura des d'un fitxer…**. No feu servir els dos alhora: cada un té les seues dades.

## La primera vegada

En obrir Compàs per primera vegada pots:

- **Continuar amb les dades de Compàs 2**, si estava en este ordinador: Compàs les troba i ho diu dalt de tot. Prem **Continua amb les meues dades**.
- **Obrir una còpia** d'un altre ordinador (un fitxer `.db`): **Ja faig servir Compàs en un altre equip → Obri una còpia…**.
- **Començar de zero**: el nom de l'entitat, el tipus, l'idioma i l'usuari administrador.

Ho explica amb detall el **Manual d'administració**.

## On es guarden les dades

Totes les dades són en un sol fitxer, `compas.db`, a la carpeta de dades de l'usuari:

| Sistema | Carpeta |
|---|---|
| Windows | `%APPDATA%\Compas` |
| Linux | `~/.local/share/compas` |
| macOS | `~/Library/Application Support/Compas` |
| Android | Dins de l'app (només s'hi arriba amb les còpies de seguretat) |

Fins a la versió 3.1.1, les dades eren en una carpeta amb el nom intern del programa (`io.github.jossanmar9.compas`). En obrir la 3.1.2 o posterior, es mouen soles a la carpeta nova.

Al costat hi ha el logotip i la carpeta `copies` amb les còpies de seguretat automàtiques. La ruta exacta ix a **Llistes i opcions → Configuració → Sistema**.

Per a fer servir una altra carpeta (per exemple, en un disc diferent), es pot posar la variable d'entorn `COMPAS_DADES` amb la carpeta abans d'obrir Compàs.

## Actualitzar

Baixa la versió nova i instal·la-la damunt, sense desinstal·lar l'anterior. Les dades es conserven.

## Desinstal·lar

- **Windows:** Configuració → Aplicacions → Compàs → Desinstal·la.
- **Linux:** `sudo apt remove compas` o `sudo dnf remove compas`; l'AppImage, esborra el fitxer.
- **macOS:** arrossega Compàs d'Aplicacions a la paperera.
- **Android:** mantín premuda la icona → **Desinstal·la**. En Android, **les dades s'esborren amb l'app**: fes abans una còpia de seguretat.

En desinstal·lar a l'ordinador, **la carpeta de dades no s'esborra**. Si vols esborrar també les dades, fes abans una còpia de seguretat i esborra la carpeta a mà.

## Des de Compàs 2

Compàs 3 no necessita PHP ni el llançador de la versió 2, i guarda les dades en una altra carpeta. Instal·la'l, obri'l i prem **Continua amb les meues dades**: les dades i el logotip es copien i la versió 2 no es toca. Quan hages comprovat que tot està bé, pots desinstal·lar la versió 2 (la seua carpeta de dades, `data` dins de la carpeta del programa, no s'esborra).

Les dues versions fan servir la mateixa base de dades, però cadascuna la seua còpia: el que faces en una no es veu en l'altra.

## Solució de problemes

**La finestra es queda en blanc (Linux).** Prova d'obrir Compàs des d'un terminal amb `WEBKIT_DISABLE_COMPOSITING_MODE=1 compas`. Passa en algunes targetes gràfiques i màquines virtuals.

**No es pot obrir perquè diu que la base de dades està ocupada.** Compàs ja està obert (potser en una altra sessió de l'ordinador). Tanca'l i torna-ho a provar.

**He perdut l'ordinador.** Instal·la Compàs en un altre i obri l'última còpia de la carpeta externa (el USB o el núvol). Si estava xifrada, et demanarà la contrasenya.

## Per a desenvolupar

Per a compilar Compàs a partir del codi, vegeu la [guia de contribució](../CONTRIBUTING.md) i l'[arquitectura](arquitectura.md).
