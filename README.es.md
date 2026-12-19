<p align="center">
  <img src="docs/imatges/logo-compas.png" alt="Compàs: Gestión libre para asociaciones" width="280">
</p>

<h1 align="center">Compàs</h1>

<p align="center"><strong>Gestión libre para asociaciones</strong></p>

<p align="center">
  Personas, socios, cuotas, remesas, escuela, agrupaciones, lotería, caja, presupuesto y junta<br>
  en un solo programa, en el ordenador de la entidad, sin nube ni suscripciones.
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/jossanmar9/compas?label=versi%C3%B3n&color=1f5aa6" alt="Última versión"></a>
  <a href="https://github.com/jossanmar9/compas/actions/workflows/rust.yml"><img src="https://github.com/jossanmar9/compas/actions/workflows/rust.yml/badge.svg" alt="Pruebas"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-AGPL--3.0--or--later-14284b" alt="Licencia AGPL-3.0-or-later"></a>
  <img src="https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS%20%C2%B7%20Android-e8a33d" alt="Windows, Linux, macOS y Android">
  <img src="https://img.shields.io/badge/SQLite-local-003B57" alt="SQLite">
</p>

<p align="center"><a href="README.md">Valencià</a> · <strong>Castellano</strong></p>

<p align="center">
  <strong>🖥️ Windows, Linux y macOS · 🔒 Datos locales · 🌐 Sin Internet · 💶 Sin suscripciones · 🆓 Software libre</strong>
</p>

<p align="center">
  <a href="../../releases/latest"><strong>⬇️ Descargar Compàs</strong></a>
  &nbsp;·&nbsp;
  <a href="https://jossanmar9.github.io/compas/es/"><strong>🌐 Web</strong></a>
  &nbsp;·&nbsp;
  <a href="docs/manual-usuario.md"><strong>📖 Manual</strong></a>
  &nbsp;·&nbsp;
  <a href="PRIVACITAT.md#privacidad-de-compàs"><strong>🔒 Privacidad</strong></a>
</p>

![Compàs: gestión libre para asociaciones](docs/imatges/banner-compas.png)

Compàs es un programa para gestionar una asociación desde un ordenador con **Windows, Linux o macOS**. Está pensado para que quien lleva la secretaría o la tesorería de una entidad pueda usarlo sin saber informática: en el inicio hay un buscador, los botones de las tareas de cada día y una lista de primeros pasos, y cada pantalla tiene su ayuda.

Sirve para **sociedades musicales, clubes deportivos, collas, muixerangas, collas castelleras, asociaciones culturales, AMPA/AFA, fallas, gaiatas, hogueras, comparsas, peñas y federaciones**. Al instalarlo eliges el tipo de entidad y Compàs se adapta: los nombres, los apartados y cuándo empieza el ejercicio.

> 🔒 **Los datos son de la asociación.** Compàs no tiene servidor, no obliga a crear ninguna cuenta, no tiene telemetría ni publicidad y no envía nada fuera del ordenador. Ni siquiera se conecta a Internet.

**Un proyecto de José Vicente Sanjuan.** Si Compàs te resulta útil, una ⭐ **estrella en GitHub** ayuda a que otras asociaciones lo encuentren.

## Contenido

- [Novedades de la versión 3](#novedades-de-la-versión-3)
- [Para qué entidades](#para-qué-entidades)
- [Qué puedes gestionar](#qué-puedes-gestionar)
- [Por qué sin nube](#por-qué-sin-nube)
- [Capturas](#capturas)
- [Instalación](#instalación)
- [Si ya usabas Compàs 2](#si-ya-usabas-compàs-2)
- [Primeros pasos](#primeros-pasos)
- [Usuarios y permisos](#usuarios-y-permisos)
- [Datos y copias de seguridad](#datos-y-copias-de-seguridad)
- [Documentación](#documentación)
- [Para desarrollar](#para-desarrollar)
- [Colaborar](#colaborar)
- [Autoría y uso de inteligencia artificial](#autoría-y-uso-de-inteligencia-artificial)
- [Aviso de responsabilidad](#aviso-de-responsabilidad)
- [Licencia](#licencia)

## Novedades de la versión 3

Compàs 3 es el mismo programa hecho de nuevo: más rápido, más fácil y con una ventana propia en Windows, Linux y macOS (ya no hace falta PHP ni ningún servidor). Los datos son los mismos y se pasan solos.

- **Más fácil de usar:** menú corto organizado por tareas, **búsqueda general** desde cualquier pantalla (<kbd>Ctrl</kbd>+<kbd>K</kbd>), botón **Atrás**, **ayuda de cada pantalla** (<kbd>F1</kbd>), **primeros pasos** en el inicio y la **ficha de cada persona** con «¿Qué quieres hacer?» (hacerla socia, cederle un instrumento, hacerle un recibo…).
- **Archivos del banco:** abre el extracto de la cuenta (Norma 43 o XML) y Compàs te dice qué ya está apuntado, qué falta (y lo añade) y si el saldo cuadra. Los **recibos devueltos** se reconocen solos y se marcan con el motivo.
- **Presupuesto** del año por categorías, al lado de lo que de verdad se ha ingresado y gastado.
- **Gráficas** de la evolución de socios, alumnos y músicos y de los ingresos y gastos de cada año.
- **Protección de datos:** exportar todos los datos de una persona y anonimizar a las que hace años que no tienen relación con la entidad.
- **Lotería:** la última entrega de papeletas se puede deshacer.
- Todos los avisos, también los de los formularios, en valenciano o castellano.

Todos los cambios, en el [registro de cambios](CHANGELOG.md).

## Para qué entidades

| Tipo | Cómo se llama | Apartados que se activan | Ejercicio |
|---|---|---|---|
| **Sociedad musical** | Socios, alumnado, agrupaciones, músicos | Escuela de música con notas y boletines, agrupaciones, repertorio, instrumentos, uniformes, lotería | Enero |
| **Club deportivo** | Socios, deportistas, entrenadores, equipos, jugadores | Escuela deportiva, equipos, licencias y revisiones médicas, categorías (prebenjamín… veterano), material y equipaciones | Septiembre (temporada) |
| **Muixeranga** | Miembros, secciones | Ensayos, actuaciones, actividades, material y ropa | Enero |
| **Colla castellera** | Miembros, secciones | Ensayos, actuaciones, actividades, material y ropa | Enero |
| **Colla** | Miembros de la colla, secciones | Secciones (dolçaina y tabal, gigantes…), escuela de la colla, material, ropa | Enero |
| **Asociación cultural** | Socios, participantes, talleres, grupos | Talleres y cursos, grupos (teatro, danza, coro…), material | Enero |
| **AMPA / AFA** | Familias asociadas, alumnado, monitores, comisiones | Actividades extraescolares, comisiones, ropa | Septiembre (curso) |
| **Falla** | Falleros y falleras | Cargos de fiesta (Fallera Mayor…), categorías infantil y mayor, lotería, ropa | Abril |
| **Gaiata** | Miembros de la comisión | Cargos de fiesta (Madrina…), lotería, ropa | Abril |
| **Hoguera** | Foguerers y foguereres | Cargos de fiesta (Bellea…), lotería, ropa | Julio |
| **Comparsa** | Comparsistas, escuadras | Escuadras, cargos de fiesta (capitanía…), trajes | Enero |
| **Peña** | Socios | Cuotas, lotería, actividades y salidas | Enero |
| **Federación** | Entidades federadas | Censo de entidades con representante y cuota anual | Enero |

Todos los tipos tienen personas, socios, cuotas y recibos, remesas, actividades con inscripciones, caja y presupuesto, junta y actas, documentos, comunicados y listados. Cada entidad puede activar o desactivar cualquier apartado, cambiar el mes en que empieza el ejercicio y cambiar de tipo cuando quiera (Listas y opciones → Configuración): los datos no se tocan.

## Qué puedes gestionar

| | |
|---|---|
| 👥 **Personas y socios** | Una ficha por persona con todo lo que tiene que ver con la entidad. Socios con número único, tipo, altas y bajas, categorías y derechos de imagen. |
| 💳 **Cuotas y recibos** | Tarifas, recibos por periodo, descuentos, cobro en mano, domiciliaciones y remesas SEPA. |
| 🏦 **Banco** | Extractos en Norma 43 o XML: cuadrar la cuenta, apuntar lo que falta y marcar los recibos devueltos. |
| 💰 **Economía** | Libro de caja, presupuesto, lotería, subvenciones y gráficas por año. |
| 🎓 **Escuela y cursos** | Cursos, grupos, horarios, matrículas, notas y boletines (de música, deportiva, de talleres o extraescolares). |
| 🎺 **Agrupaciones** | Banda, equipos o secciones con los miembros, hojas de asistencia y el catálogo del repertorio. |
| 👕 **Material** | Instrumentos, material y uniformes, con cesiones y contrato para firmar. |
| 📅 **Actividades** | Salidas, cenas, competiciones o talleres con inscripciones y recibos. |
| 🏛️ **Junta y actas** | Cargos, historial, convocatorias, actas y certificados. |
| 📊 **Listados y certificados** | Para imprimir, guardar en PDF o exportar a Excel o CSV. |
| 🔒 **Protección de datos** | Consentimientos, registro de actividades de tratamiento, exportar los datos de una persona y anonimizar. |
| 💾 **Copias de seguridad** | Automáticas, en una carpeta externa y, si quieres, cifradas. |

<details>
<summary><strong>Ver todas las funcionalidades</strong></summary>

<br>

| Módulo | Qué hace |
|---|---|
| **Fácil de usar** | Inicio con «¿Qué buscas?» y las tareas de cada día. Búsqueda general desde cualquier pantalla (<kbd>Ctrl</kbd>+<kbd>K</kbd> o <kbd>/</kbd>): personas, socios, alumnos, recibos, obras, instrumentos, actividades, documentos… Botón Atrás y camino de cada ficha. Ayuda de cada pantalla (<kbd>F1</kbd>). Primeros pasos para dejarlo a punto. Se puede usar con el teclado y con lectores de pantalla, en modo claro y oscuro. |
| **Personas** | Registro único: cada persona se apunta una vez y puede ser socia, miembro de un grupo, alumna, profesora y tutora a la vez. Desde su ficha se hace todo: «¿Qué quieres hacer?» lleva a cada acción ya con la persona elegida. Cuando un menor cumple 18 años sin DNI o teléfono, se avisa. |
| **Derechos de imagen** | Quién autoriza fotos y vídeos y cuándo lo firmó, hojas de consentimiento para imprimir y listado de quién puede salir. |
| **Socios** | Número único que no se vuelve a dar, tipos de socio propios, altas y bajas, hoja de alta, etiquetas y antigüedad para las insignias. |
| **Categorías de edad** | Las define cada entidad; la de cada persona se calcula sola. |
| **Actividades** | Fecha, lugar, precio y plazas; inscripciones, lista para imprimir y un recibo por inscripción. |
| **Licencias** | Licencias federativas por temporada, con caducidad y revisión médica, y aviso antes de que caduquen. |
| **Cargos de fiesta** | Fallera Mayor, Bellea, Madrina, capitanía… de cada ejercicio, con historial y certificado. |
| **Entidades federadas** | Para federaciones: CIF, representante y cuota anual cobrada con recibos. |
| **Escuela** | Cursos y evaluaciones, asignaturas, aulas, profesorado, grupos con horario, matrículas, NIA y tutores. Alta de alumno con la familia y los grupos en una sola pantalla. Asistente para pasar al curso siguiente. |
| **Notas y boletines** | Las notas de cada grupo y evaluación, y boletines en A4 con el logotipo. |
| **Agrupaciones** | Miembros con instrumento, posición o tarea; hojas de asistencia en Excel. |
| **Repertorio** | Catálogo del archivo musical: título, tipo, autoría, agrupaciones, número de archivo, ubicación y estado. Búsqueda, filtros, impresión, CSV e importación. |
| **Instrumentos y material** | Inventario, mantenimientos y cesiones con aviso de devoluciones vencidas; contrato de cesión con los datos del tutor si es menor. |
| **Uniformes** | Por talla: compras, ventas, préstamos y existencias. |
| **Cuotas y recibos** | Tarifas de socio, matrícula y clases; recibos por periodo con descuentos de socio, de hermanos y propios; cobro en efectivo, transferencia o domiciliación; quién debe dinero. |
| **Remesas** | Mandatos SEPA con el IBAN validado y orden de domiciliación para firmar; archivo XML (pain.008) para la banca electrónica. |
| **Archivos del banco** | Extracto en Norma 43 o camt.053: cada movimiento se busca en el libro de caja; los que faltan se añaden eligiendo la categoría y se compara el saldo. Avisos de devoluciones (camt.054, pain.002 o el mismo extracto): los recibos devueltos se marcan de una vez con el motivo. |
| **Lotería** | Talonarios, entregas de papeletas (se pueden deshacer), participaciones para imprimir, liquidación y resumen: lo que hay en la caja y lo que hay que pagar a la administración. |
| **Libro de caja** | Ingresos y gastos por banco y caja, con saldo. Recibos, remesas, lotería y subvenciones entran solos. Resumen por categorías y CSV. |
| **Presupuesto** | Lo previsto de cada categoría, lo que ya se ha hecho y cómo va, con la propuesta a partir del año anterior. |
| **Gráficas** | Socios, alumnos y músicos de cada año e ingresos y gastos, con la tabla de cifras. |
| **Subvenciones** | Organismo, estado, plazos e importes; requisitos para justificar, cobros y gastos imputados, relación de gastos y copia para el año siguiente. |
| **Junta y actas** | Cargos con historial, aviso de renovación, convocatorias, actas y certificados de acuerdos. |
| **Documentos** | Estatutos, actas, pólizas, contratos… guardados dentro de Compàs, con aviso de caducidad. Registro de actividades de tratamiento (RGPD). |
| **Profesorado** | Certificado de delitos de naturaleza sexual, con aviso si falta. |
| **Comunicados** | Listas de correo para copiar en CCO y registro de lo enviado. Compàs no envía nada. |
| **Listados y certificados** | Alumnos por grupo con los teléfonos de los tutores, socios por número, músicos por instrumento, categorías, licencias, datos para la memoria. Certificados con el logotipo. PDF, Excel o CSV. |
| **Importación** | Personas, socios, alumnado y repertorio desde Excel, LibreOffice o CSV, con revisión y sin duplicar. |
| **Protección de datos** | Exportar todos los datos de una persona en Excel y anonimizar a las que hace años que no tienen relación, conservando la contabilidad. |
| **Administración** | Cuentas con tres roles, configuración y logotipo, módulos y avisos, registro de actividad y copias de seguridad. |

Todo el programa está en **valenciano y castellano**.

Compàs hace **recibos**, no facturas: las facturas deben cumplir el reglamento de los sistemas de facturación (Verifactu) y hay que hacerlas con un programa preparado para ello.

</details>

## Por qué sin nube

| | Compàs | Plataformas en línea |
|---|---|---|
| Dónde están los datos | En el ordenador de la entidad | En el servidor de la empresa |
| Quién puede verlos | Solo quien usa el ordenador | La empresa y sus proveedores |
| Recogida de datos y analítica | Ninguna | Habitual |
| Funciona sin Internet | Sí | No |
| Coste | Gratuito y libre (AGPL) | Suscripción |
| Si el proyecto desaparece | El programa y los datos siguen | Dependes de que el servicio siga |

Las plataformas en línea tienen ventajas reales (una app para los socios, pagar con tarjeta, acceso desde cualquier lugar), pero los datos de socios, familias y menores pasan a manos de un tercero. Compàs elige el otro camino: los extractos del banco, las remesas y los correos se preparan en el ordenador y los enviáis vosotros.

## Capturas

| | |
|---|---|
| ![Inicio de Compàs](docs/imatges/es/web-inici.webp) | ![Ficha de una persona](docs/imatges/es/web-persona.webp) |
| **Inicio:** el buscador, las tareas de cada día y los avisos. | **Ficha de una persona:** sus datos y «¿Qué quieres hacer?». |
| ![Archivos del banco](docs/imatges/es/web-banc.webp) | ![Presupuesto](docs/imatges/es/web-pressupost.webp) |
| **Archivos del banco:** qué cuadra, qué falta y los recibos devueltos. | **Presupuesto:** lo previsto y lo que ya se ha hecho. |

Hay más capturas, paso a paso, en el [manual de usuario](docs/manual-usuario.md) y en la [web](https://jossanmar9.github.io/compas/es/).

## Instalación

**Requisitos:** Windows 10 u 11, Linux de 64 bits (Ubuntu 22.04 o posterior, Debian 12, Fedora…), macOS 11 o posterior o Android 7 o posterior, y unos 30 MB de disco. No hace falta Internet ni instalar nada más.

Descarga la [última versión](../../releases/latest):

| Sistema | Archivo | Cómo se instala |
|---|---|---|
| **Windows** | `Compas-X.Y.Z-windows.exe` | Ábrelo y sigue los pasos. No pide permisos de administrador. |
| **Debian, Ubuntu, Linux Mint…** | `compas_X.Y.Z_amd64.deb` | `sudo apt install ./compas_X.Y.Z_amd64.deb` o ábrelo con el instalador de programas. |
| **Fedora, openSUSE…** | `compas-X.Y.Z.x86_64.rpm` | `sudo dnf install ./compas-X.Y.Z.x86_64.rpm` |
| **Cualquier Linux** | `Compas-X.Y.Z-linux-x86_64.AppImage` | Sin instalar: hazlo ejecutable y ábrelo. |
| **macOS** | `Compas-X.Y.Z-macos.dmg` | Ábrelo y arrastra Compàs a Aplicaciones. |
| **Android** (móvil o tableta) | `Compas-X.Y.Z-android.apk` | Ábrelo en el móvil y permite instalar aplicaciones de esta fuente. Las copias se guardan dentro de la app: guarda una de vez en cuando. |

Compàs **todavía no está firmado digitalmente**, así que la primera vez Windows (SmartScreen) y macOS (Gatekeeper) pueden avisar. En Windows: **Más información → Ejecutar de todas formas**. En macOS: clic derecho sobre Compàs → **Abrir**. El código es público y los paquetes se hacen automáticamente en GitHub Actions. Más detalles en la [guía de instalación](docs/guia-instalacion.md).

**Actualizar:** instala la versión nueva encima; los datos se conservan.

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

- Todos los datos están en un solo archivo, `compas.db`, en la carpeta de datos del usuario: `%APPDATA%\io.github.jossanmar9.compas` en Windows, `~/.local/share/io.github.jossanmar9.compas` en Linux y `~/Library/Application Support/io.github.jossanmar9.compas` en macOS. La ruta exacta sale en Listas y opciones → Configuración.
- Compàs **no abre ningún puerto ni se conecta a Internet**: no envía estadísticas, informes de errores ni comprobaciones de actualizaciones. Ver la [declaración de privacidad](PRIVACITAT.md#privacidad-de-compàs).
- **Copias automáticas** la primera vez de cada día y al cerrar si ha habido cambios, con rotación (una semana entera, una por semana del último mes y una por mes del último año).
- **Carpeta externa** (un USB o una carpeta sincronizada) y **cifrado** con contraseña, para que un USB perdido no exponga datos de menores.
- **Restaurar** una copia es un clic, y antes se guarda una copia de lo que había.
- Los **documentos** de la entidad se guardan dentro de `compas.db`, así que entran en las copias.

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

Compàs 3 está hecho en **Rust** (el núcleo, con SQLite) y **Svelte** (la interfaz), dentro de una ventana de **Tauri**. El código está en la carpeta [`rust/`](rust/); la versión 2 (PHP) se conserva en `app/`, `src/` y `launcher/` como referencia y para las pruebas de compatibilidad de datos.

```
cd rust/ui && npm ci && npm run build        # la interfaz
cd .. && cargo run -p compas-app             # la app
cargo test -p compas-core                    # las pruebas del núcleo
python3 rust/proves/compatibilitat.py        # (desde la raíz) los datos son los mismos que los de la versión 2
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
4. GitHub Actions (`publica.yml`) pasa las pruebas, hace los paquetes para Windows, Linux y macOS y los manuales en PDF, y lo publica en una *release* con las notas del CHANGELOG. La web se actualiza sola.

## Colaborar

Consulta la [guía de contribución](CONTRIBUTING.md). Si has encontrado una posible vulnerabilidad, comunícala **en privado** siguiendo la [política de seguridad](SECURITY.md).

¿Has encontrado un error o tienes una propuesta? Abre una [incidencia](../../issues/new/choose): un formulario te guía paso a paso. No pongas datos reales de personas en el texto ni en las capturas.

## Autoría y uso de inteligencia artificial

Compàs es un proyecto de **José Vicente Sanjuan**, que ha definido sus funciones, ha revisado su funcionamiento y lo mantiene.

Este proyecto se ha desarrollado con la ayuda de una inteligencia artificial (Claude, de Anthropic), que ha generado buena parte del código y de la documentación a partir de las especificaciones y las revisiones del proyecto.

## Aviso de responsabilidad

Compàs es software libre y se distribuye tal cual, sin ninguna garantía (licencia AGPL-3.0). El autor no se hace responsable de la pérdida de datos ni de ningún otro daño, directo o indirecto, que pueda derivarse del uso del programa, de un error, de una actualización o de una configuración incorrecta. Cada entidad es responsable de sus datos y de hacer copias de seguridad periódicas en un lugar externo.

En la configuración inicial, Compàs pide aceptar este aviso.

## Licencia

Copyright © 2026 José Vicente Sanjuan.

Compàs es software libre distribuido bajo la licencia **GNU Affero General Public License v3 o posterior (AGPL-3.0-or-later)**. Puedes usarlo, estudiarlo, modificarlo y redistribuirlo de acuerdo con los términos de la licencia. El texto válido es el original en inglés ([LICENSE](LICENSE)); en [LLICENCIA.md](LLICENCIA.md) hay un resumen orientativo en valenciano y castellano.

Si se modifica Compàs y se ofrece a los usuarios a través de una red, la licencia AGPL exige que estos usuarios tengan acceso al código fuente de la versión modificada.

Compàs incluye [SQLite](https://www.sqlite.org/copyright.html) (dominio público), [Tauri](https://tauri.app) (MIT o Apache-2.0), [Svelte](https://svelte.dev) (MIT) y la tipografía [Atkinson Hyperlegible Next](https://www.brailleinstitute.org/freefont/) (SIL Open Font License), entre otras bibliotecas libres.
