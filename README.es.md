<p align="center">
  <img src="docs/imatges/logo-compas.png" alt="Compàs" width="240">
</p>

# Compàs

[![Versión](https://img.shields.io/github/v/release/jossanmar9/compas?label=versi%C3%B3n&color=1d4f9c)](../../releases/latest)
[![Licencia](https://img.shields.io/badge/licencia-AGPL--3.0--or--later-10233f)](LICENSE)
[![Windows 10 y 11](https://img.shields.io/badge/Windows-10%20%7C%2011-1d4f9c)](../../releases/latest)
[![Linux: .deb, .rpm y AppImage](https://img.shields.io/badge/Linux-.deb%20%7C%20.rpm%20%7C%20AppImage-2e7d32)](../../releases/latest)
[![macOS 11 o posterior](https://img.shields.io/badge/macOS-11%2B-6a3d9a)](../../releases/latest)
[![Android 7 o posterior](https://img.shields.io/badge/Android-.apk%20%7C%207%2B-e9551f)](../../releases/latest)
[![Pruebas](https://github.com/jossanmar9/compas/actions/workflows/rust.yml/badge.svg)](https://github.com/jossanmar9/compas/actions/workflows/rust.yml)

[Valencià](README.md) · **Castellano**

Compàs es un programa para llevar una asociación: socios y cuotas, remesas al banco, escuela, agrupaciones, lotería, caja, junta y documentos. Se instala en el ordenador de la entidad (Windows, Linux o macOS) o en un móvil Android, funciona sin Internet y es gratuito.

[Descárgalo](../../releases/latest) · [Web](https://jossanmar9.github.io/compas/es/) · [Manual](docs/manual-usuario.md) · [Privacidad](PRIVACITAT.md#privacidad-de-compàs)

![Compàs](docs/imatges/banner-compas-es.png)

## Por qué lo hice

Soy José Vicente Sanjuan. Fui seis años presidente de la Societat Musical de Massalfassar, y en todo ese tiempo eché de menos un programa para llevar la sociedad que fuera sencillo y que no costara dinero: la mayoría de las bandas van muy justas, y los programas de gestión no son baratos.

No sé programar, pero sigo de cerca lo que pasa con la inteligencia artificial, y probé a hacer con ella el programa que me habría gustado tener. Primero fue para sociedades musicales; ahora también lo pueden usar clubes deportivos, collas, muixerangues, colles castelleres, asociaciones culturales, AMPA y AFA, fallas, gaiatas, hogueras, comparsas, peñas, federaciones y cualquier otra asociación.

Hay unas cuantas cosas que he querido desde el principio:

- Los datos se quedan en el ordenador de la entidad. No hay servidor, no hace falta crear ninguna cuenta y el programa no se conecta a Internet para nada: ni estadísticas, ni informes de errores, ni comprobar actualizaciones.
- Tiene que servir a quien lleva la secretaría o la tesorería sin saber de informática. Por eso en el inicio hay un buscador y los botones de las tareas de cada día, y cada pantalla tiene su ayuda (<kbd>F1</kbd>).
- Es gratuito y libre (AGPL). Si un día dejáis de usarlo, los datos siguen en vuestra carpeta.
- Todo está en valenciano y en castellano.

Si os resulta útil, una estrella en GitHub ayuda a que otras entidades lo encuentren.

## Qué hace

Al instalarlo eliges el tipo de entidad, y Compàs cambia los nombres (socios, falleros, comparsistas, familias…), los apartados que se ven y el mes en que empieza el ejercicio. Todos los apartados se pueden activar o desactivar después.

- **Personas y socios.** Cada persona se apunta una vez, aunque sea socia, músico y madre de un alumno. Desde su ficha se hace todo lo que tiene que ver con ella.
- **Cuotas, recibos y remesas.** Tarifas, recibos por periodo con descuentos, cobro en mano o domiciliado, mandatos SEPA y el archivo para la banca electrónica.
- **Banco.** Abres el extracto (Norma 43 o XML) y Compàs te dice qué ya está apuntado, qué falta y si el saldo cuadra. Los recibos devueltos se marcan con el motivo.
- **Caja y presupuesto.** Libro de caja por banco y caja, presupuesto por categorías al lado de lo que ya se ha gastado, y gráficas de cada año.
- **Escuela.** Cursos, grupos, horarios, matrículas, notas y boletines. Sirve para una escuela de música, una escuela deportiva, talleres o extraescolares.
- **Agrupaciones y material.** Quién toca o juega en cada formación, el repertorio del archivo, instrumentos, uniformes y cesiones con contrato.
- **Actividades, licencias y cargos.** Inscripciones con recibo, licencias federativas con aviso de caducidad, cargos de fiesta con historial.
- **Lotería y subvenciones.** Talonarios, entregas, liquidación; plazos y justificación de cada subvención.
- **Junta, documentos y comunicados.** Cargos, actas, certificados, estatutos y pólizas guardados dentro del programa, y listas de correo para enviar en copia oculta.
- **Protección de datos.** Consentimientos y derechos de imagen, los datos de una persona en un Excel cuando los pide, y anonimizar a quien hace años que no tiene relación con la entidad.
- **Copias de seguridad** automáticas, también en un USB o una carpeta sincronizada, y cifradas si quieres.
- **Para todo el mundo:** letra más grande y contraste alto, un modo básico con el menú más corto, el botón **Deshacer** y datos de ejemplo para probarlo antes de empezar.

Compàs hace recibos, no facturas: las facturas se tienen que hacer con un programa de facturación que cumpla Verifactu.

<details>
<summary>Qué se activa para cada tipo de entidad</summary>

<br>

| Tipo | Apartados propios | El ejercicio empieza |
|---|---|---|
| Sociedad musical | Escuela de música, agrupaciones, repertorio, instrumentos, uniformes, lotería | Enero |
| Club deportivo | Escuela deportiva, equipos, licencias y revisiones médicas, categorías, equipaciones | Septiembre |
| Muixeranga y colla castellera | Secciones, ensayos, actuaciones, material y ropa | Enero |
| Colla | Secciones (dulzaina y tabal, gigantes…), escuela, material, ropa | Enero |
| Asociación cultural | Talleres y cursos, grupos de teatro, danza o coro | Enero |
| AMPA / AFA | Extraescolares con recibos por familia, comisiones | Septiembre |
| Falla | Cargos de fiesta, categorías infantil y mayor, lotería | Abril |
| Gaiata | Cargos de fiesta, lotería | Abril |
| Hoguera | Cargos de fiesta, lotería | Julio |
| Comparsa | Escuadras, cargos de fiesta, trajes | Enero |
| Peña | Cuotas, lotería, salidas | Enero |
| Federación | Entidades federadas con representante y cuota anual | Enero |
| Otra asociación | Para cualquier otra entidad (vecinos, cofradías, comisiones de fiestas, jubilados…): los apartados básicos, y activas los que necesites | Enero |

</details>

Todos los cambios de cada versión están en el [registro de cambios](CHANGELOG.md).

## Capturas

| | |
|---|---|
| ![Inicio de Compàs](docs/imatges/es/web-inici.webp) | ![Ficha de una persona](docs/imatges/es/web-persona.webp) |
| **Inicio:** el buscador, las tareas de cada día y los avisos. | **Ficha de una persona:** sus datos y «¿Qué quieres hacer?». |
| ![Archivos del banco](docs/imatges/es/web-banc.webp) | ![Presupuesto](docs/imatges/es/web-pressupost.webp) |
| **Archivos del banco:** qué cuadra, qué falta y los recibos devueltos. | **Presupuesto:** lo previsto y lo que ya se ha hecho. |

Hay más capturas en el [manual de usuario](docs/manual-usuario.md) y en la [web](https://jossanmar9.github.io/compas/es/).

## Instalación

Hace falta Windows 10 u 11, Linux de 64 bits (Ubuntu 22.04 o posterior, Debian 12, Fedora…), macOS 11 o posterior o Android 7 o posterior, y unos 30 MB de disco. No hace falta Internet ni instalar nada más.

Descarga la [última versión](../../releases/latest):

| Sistema | Archivo | Cómo se instala |
|---|---|---|
| **Windows** | `Compas-X.Y.Z-windows.exe` | Ábrelo y sigue los pasos. No pide permisos de administrador. |
| **Debian, Ubuntu, Linux Mint…** | `compas_X.Y.Z_amd64.deb` | `sudo apt install ./compas_X.Y.Z_amd64.deb` o ábrelo con el instalador de programas. |
| **Fedora, openSUSE…** | `compas-X.Y.Z.x86_64.rpm` | `sudo dnf install ./compas-X.Y.Z.x86_64.rpm` |
| **Cualquier Linux** | `Compas-X.Y.Z-linux-x86_64.AppImage` | Sin instalar: hazlo ejecutable y ábrelo. |
| **macOS** | `Compas-X.Y.Z-macos.dmg` | Ábrelo y arrastra Compàs a Aplicaciones. |
| **Android** (móvil o tableta) | `Compas-X.Y.Z-android-arm64.apk` (o `-android.apk`, para cualquier Android, también los viejos) | Ábrelo en el móvil y permite instalar aplicaciones de esta fuente. Las copias se guardan dentro de la app: guarda una de vez en cuando. |

Compàs todavía no está firmado digitalmente, así que la primera vez Windows (SmartScreen) y macOS (Gatekeeper) pueden avisar. En Windows: **Más información → Ejecutar de todas formas**. En macOS: clic derecho sobre Compàs → **Abrir**. Los paquetes se hacen en GitHub Actions a partir del código público. Más detalles en la [guía de instalación](docs/guia-instalacion.md).

Para actualizar, instala la versión nueva encima: los datos se conservan.

## Si ya usabas Compàs 2

Instala Compàs 3 en el mismo ordenador y ábrelo. La primera vez te dirá **«Ya usabas Compàs en este ordenador»**: pulsa **Continúa con mis datos**. Los datos (y el logotipo) se copian a la versión nueva; la carpeta de la versión anterior no se toca, así que puedes volver a ella si hace falta. Si los datos están en otro ordenador, haz allí una copia de seguridad y ábrela con **Abrir una copia…** («Ya uso Compàs en otro equipo») en la primera pantalla.

Después puedes desinstalar la versión 2. Las dos versiones usan la misma base de datos, pero cada una su copia: lo que hagas en una no se ve en la otra.

## Primeros pasos

La primera vez, Compàs pide el nombre y el **tipo de entidad** y crea la cuenta de administrador. Te dará un **código de recuperación**: guárdalo, es la única manera de entrar si olvidas la contraseña.

Después, en el inicio tienes los **Primeros pasos**, que se marcan solos a medida que se hacen:

1. Los datos de la entidad (CIF y dirección) y el logotipo.
2. Las personas: una a una o importadas desde Excel.
3. Las cuotas y la cuenta del banco, para hacer recibos y remesas.
4. El curso, si hay escuela.
5. Las cuentas de las otras personas que usarán Compàs.
6. Una carpeta externa para las copias de seguridad.

El [manual de usuario](docs/manual-usuario.md) explica cada proceso paso a paso con capturas.

## Usuarios y permisos

Puede haber una cuenta por persona, con tres roles:

| Qué se puede hacer | Administrador/a | Usuario/a | Consultor/a |
|---|:---:|:---:|:---:|
| Personas, socios, escuela, agrupaciones y material | ✔ | ✔ | Consulta parcial |
| Actividades, licencias, cargos y entidades federadas | ✔ | ✔ | — |
| Cuotas, recibos, remesas, banco, caja, presupuesto, lotería y subvenciones | ✔ | ✔ | — |
| Junta, actas, documentos y comunicados | ✔ | ✔ | — |
| Listados, certificados, exportación e importación | ✔ | ✔ | — |
| Hacer copias de seguridad | ✔ | ✔ | — |
| Configuración, módulos, datos del banco y descuentos | ✔ | — | — |
| Cuentas, restaurar copias, cifrado y protección de datos | ✔ | — | — |

El consultor no ve importes, IBAN ni economía. Las contraseñas se guardan con hash, hay un bloqueo temporal tras cinco intentos fallidos y el **registro de actividad** anota quién ha creado, modificado, eliminado o exportado cada cosa.

## Datos y copias de seguridad

- Todos los datos están en un solo archivo, `compas.db`, en la carpeta de datos del usuario: `%APPDATA%\Compas` en Windows, `~/.local/share/compas` en Linux y `~/Library/Application Support/Compas` en macOS. En Android están dentro de la app, y solo se sacan con una copia de seguridad. La ruta exacta sale en Listas y opciones → Configuración.
- Compàs no abre ningún puerto ni se conecta a Internet: no envía estadísticas, informes de errores ni comprobaciones de actualizaciones. Ver la [declaración de privacidad](PRIVACITAT.md#privacidad-de-compàs).
- Copias automáticas la primera vez de cada día y al cerrar si ha habido cambios, con rotación (una semana entera, una por semana del último mes y una por mes del último año).
- Carpeta externa (un USB o una carpeta sincronizada) y cifrado con contraseña, para que un USB perdido no exponga datos de menores.
- Restaurar una copia es un clic, y antes se guarda una copia de lo que había.
- Los documentos de la entidad se guardan dentro de `compas.db`, así que entran en las copias.

> Los datos contienen información personal, también de menores. La entidad es la responsable de tratarlos de acuerdo con la normativa de protección de datos.

## Documentación

| Documento | Valencià | Castellano |
|---|---|---|
| Manual de usuario, paso a paso con capturas | [Manual](docs/manual-usuari.md) | [Manual](docs/manual-usuario.md) |
| Manual de administración: configuración, cuentas, copias, protección de datos y actualizaciones | [Manual](docs/manual-administracio.md) | [Manual](docs/manual-administracion.md) |
| Guía de instalación | [Guia](docs/guia-installacio.md) | [Guía](docs/guia-instalacion.md) |
| Declaración de privacidad | [Privacitat](PRIVACITAT.md) | [Privacidad](PRIVACITAT.md#privacidad-de-compàs) |
| Arquitectura y detalles técnicos | [Arquitectura](docs/arquitectura.md) | [Arquitectura](docs/arquitectura.es.md) |
| Registro de cambios | [CHANGELOG](CHANGELOG.md) | Resumen en castellano en cada versión |

Cada versión publicada lleva los manuales en PDF.

## Para desarrollar

Compàs 3 está hecho en Rust (el núcleo, con SQLite) y Svelte (la interfaz), dentro de una ventana de Tauri. El código está en la carpeta [`rust/`](rust/). La versión 2 (PHP) está archivada en la rama [`versio-2`](../../tree/versio-2).

```
cd rust/ui && npm ci && npm run build        # la interfaz
cd .. && cargo run -p compas-app             # la app
cargo test -p compas-core                    # las pruebas del núcleo
```

Más detalles en [arquitectura](docs/arquitectura.es.md) y en la [guía de contribución](CONTRIBUTING.md).

### Publicar una versión

1. Cambia el número en `rust/Cargo.toml`, `rust/app/tauri.conf.json` y `rust/ui/package.json`.
2. En el [CHANGELOG](CHANGELOG.md), añade el apartado de la versión arriba, por ejemplo `## [3.0.1] - 2027-01-15`.
3. Sube los cambios y, después, la etiqueta:
   ```
   git pull
   git tag v3.0.1
   git push origin v3.0.1
   ```
4. GitHub Actions (`publica.yml`) pasa las pruebas, hace los paquetes para Windows, Linux, macOS y Android y los manuales en PDF, y lo publica en una *release* con las notas del CHANGELOG. La web se actualiza sola.

## Colaborar

Consulta la [guía de contribución](CONTRIBUTING.md). Si has encontrado una posible vulnerabilidad, comunícala en privado siguiendo la [política de seguridad](SECURITY.md).

Para avisar de un error o proponer algo, abre una [incidencia](../../issues/new/choose) o escribe a compas.lliure@gmail.com. No pongas datos reales de personas en el texto ni en las capturas.

## Autoría y uso de inteligencia artificial

Compàs lo he hecho yo, José Vicente Sanjuan, con la ayuda de Claude, una inteligencia artificial de Anthropic. Claude ha escrito buena parte del código y de la documentación; yo he decidido qué tenía que hacer el programa, lo he probado y lo mantengo.

## Aviso de responsabilidad

Compàs es software libre y se distribuye tal cual, sin ninguna garantía (licencia AGPL-3.0). El autor no se hace responsable de la pérdida de datos ni de ningún otro daño, directo o indirecto, que pueda derivarse del uso del programa, de un error, de una actualización o de una configuración incorrecta. Cada entidad es responsable de sus datos y de hacer copias de seguridad periódicas en un lugar externo.

En la configuración inicial, Compàs pide aceptar este aviso.

## Licencia

Copyright © 2026 José Vicente Sanjuan.

Compàs es software libre distribuido bajo la licencia **GNU Affero General Public License v3 o posterior (AGPL-3.0-or-later)**. Puedes usarlo, estudiarlo, modificarlo y redistribuirlo de acuerdo con los términos de la licencia. El texto válido es el original en inglés ([LICENSE](LICENSE)); en [LLICENCIA.md](LLICENCIA.md) hay un resumen orientativo en valenciano y castellano.

Si se modifica Compàs y se ofrece a los usuarios a través de una red, la licencia AGPL exige que estos usuarios tengan acceso al código fuente de la versión modificada.

Compàs incluye [SQLite](https://www.sqlite.org/copyright.html) (dominio público), [Tauri](https://tauri.app) (MIT o Apache-2.0), [Svelte](https://svelte.dev) (MIT) y la tipografía [Atkinson Hyperlegible Next](https://www.brailleinstitute.org/freefont/) (SIL Open Font License), entre otras bibliotecas libres.
