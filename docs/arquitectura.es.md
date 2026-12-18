# Arquitectura de Compàs

*[Valencià](arquitectura.md) · Castellano*

Compàs 3 es un programa de escritorio hecho en **Rust** y **Svelte** dentro de una ventana de **Tauri**. No tiene servidor ni abre ningún puerto: la interfaz habla con el núcleo por las órdenes de Tauri (IPC), dentro del mismo programa.

## Piezas

```text
rust/
  core/        el núcleo (compas-core): base de datos, reglas, permisos, documentos y textos. Sin interfaz.
    lang/      ca.json y es.json (los textos, exportados de la versión 2 con eines/textos-rust.php) y app-*.json (los propios de la 3)
    tests/     pruebas del núcleo
  app/         la app de Tauri (compas-app): solo pasa las órdenes de la interfaz al núcleo
  ui/          la interfaz (Svelte 5 + TypeScript + Vite)
  proves/      compatibilitat.py: la versión 2 (PHP) y la 3 abren los mismos datos y las mismas copias cifradas
src/schema.sql el esquema de la base de datos, compartido con la versión 2
eines/         capturas de los manuales (captures.py), PDF (pdf.sh), web (web.php) y entidad grande de prueba
docs/          manuales, guías y capturas (imatges/)
app/ src/ launcher/  la versión 2 (PHP), que se conserva para las pruebas de compatibilidad
```

## El núcleo (`rust/core`)

Una struct `Compas` tiene la conexión SQLite abierta, el usuario que ha entrado y los textos. Todas las operaciones son métodos de `Compas` y **comprueban los permisos** al principio (`self.requereix("economia.edit")`): la interfaz no decide nada.

| Módulo | Qué hace |
|---|---|
| `db.rs` | Abre la base de datos, la función `CLAU()` y el orden `COLLATE ALFA` (alfabético sin tildes), y pone al día el esquema (tablas y columnas que faltan) sin tocar el `user_version` de la versión 2. |
| `entitats.rs` | **Entidades genéricas**: cada tabla sencilla se describe una vez (campos, tipos, obligatorios, referencias, filtros, listas hijas y validaciones) y la misma lista, ficha y formulario sirven para todas. |
| `persones.rs`, `socis.rs` | Personas (búsqueda sin tildes, duplicados, mayores de edad) y socios (número único que no se vuelve a dar). |
| `escola.rs` | Cursos, grupos, horarios, matrículas, alta de alumno, notas, boletines y paso de curso. |
| `economia.rs` | Tarifas, recibos, descuentos, domiciliaciones, remesas y el archivo SEPA (pain.008). |
| `banc.rs` | Lectura de archivos del banco (Norma 43, camt.053, camt.054, pain.002), conciliación con el libro de caja y recibos devueltos. |
| `caixa.rs`, `pressupost.rs` | Libro de caja (movimientos apuntados y los que se calculan: recibos, remesas, lotería, subvenciones), presupuesto y evolución por años. |
| `loteria.rs` | Sorteos, talonarios, entregas (y deshacerlas) y liquidación. |
| `associacio.rs`, `pagines.rs` | Agrupaciones, instrumentos, uniformes, junta, actividades, subvenciones, documentos y las pantallas propias (inicio, junta, repertorio, comunicados…). |
| `documents.rs`, `informes.rs` | Documentos para imprimir (certificados, actas, contratos, boletines…) y listados; se generan como bloques que la interfaz pinta. |
| `importacio.rs`, `fulls.rs`, `xlsx.rs` | Importar desde Excel, LibreOffice o CSV y hacer hojas de Excel. |
| `cerca.rs` | Búsqueda general y primeros pasos. |
| `rgpd.rs` | Exportar los datos de una persona y anonimizar. |
| `copies.rs`, `xifrat.rs` | Copias de seguridad (`VACUUM INTO`), rotación, carpeta externa y cifrado compatible con la versión 2. |
| `usuaris.rs` | Cuentas, roles, entrada, bloqueo y recuperación del acceso. |
| `textos.rs` | Los textos en valenciano y castellano con el vocabulario de cada tipo de entidad. |

Los errores (`Error`) ya llevan el mensaje traducido y, si es de un campo, qué campo.

## La app (`rust/app`)

Cada orden de Tauri (`#[tauri::command]`) bloquea el `Compas` (un `Mutex`), llama al núcleo y devuelve el resultado en JSON. Los datos están en la carpeta de datos del usuario (`app_data_dir`) o en la que diga `COMPAS_DADES`. Al cerrar la ventana se hace la copia de cierre.

## La interfaz (`rust/ui`)

- **Svelte 5** con runas (`$state`, `$derived`, `$effect`) y TypeScript.
- `lib/api.ts`: los tipos y una función por cada orden del núcleo.
- `lib/rutes.svelte.ts`: rutas con el `#` de la dirección (`#/persona?id=12`), para que Atrás funcione.
- `lib/i18n.svelte.ts`: los textos (los da el núcleo) y las fechas e importes en formato local.
- `lib/validacio.ts`: los avisos de los formularios en el idioma de Compàs.
- `pages/`: una página por pantalla; `Llista`, `Fila` y `FilaForm` sirven para todas las entidades genéricas.
- `components/`: la búsqueda general, la ayuda, las gráficas, los campos…
- La tipografía es Atkinson Hyperlegible Next (incluida, sin Internet). Modo claro y oscuro según el sistema.

## Modelo de datos

SQLite, en un solo archivo `compas.db`. El esquema es `src/schema.sql`, el mismo de la versión 2, así que las dos versiones abren los mismos datos; la 3 añade lo que necesita (por ejemplo, la tabla `pressupostos`).

- **Personas** es la tabla central: socios, alumnos, profesores, miembros, tutorías, mandatos, recibos, cesiones… apuntan a ella con `persona_id`.
- Nada con historial se borra: las bajas cambian el estado y ponen la fecha.
- Los documentos de la entidad se guardan dentro (`document_fitxers`), y por tanto en las copias.
- La configuración está en la tabla `config` (clave-valor).
- La `auditoria` apunta quién ha hecho cada cosa.

## Seguridad

- Ningún puerto abierto ni ninguna conexión a Internet. La política de contenido de la ventana (CSP) solo deja cargar lo que va dentro del programa.
- Contraseñas con bcrypt (compatibles con la versión 2), bloqueo tras cinco intentos fallidos y código de recuperación guardado con hash.
- Permisos en el núcleo para cada operación; el rol consultor no ve importes ni IBAN.
- Copias externas cifradas con XChaCha20-Poly1305 y clave derivada con Argon2id.
- Consultas SQL siempre con parámetros.

## Pruebas

- `cargo test -p compas-core`: pruebas del núcleo (personas, socios, escuela, economía, remesas, banco, presupuesto, protección de datos, importación, documentos…).
- `python3 rust/proves/compatibilitat.py`: la versión 2 y la 3 abren los mismos datos, hacen los mismos documentos y CSV y leen las mismas copias cifradas.
- `npm run check` en `rust/ui`: tipos de la interfaz.
- GitHub Actions (`rust.yml`) lo pasa todo y compila la app para Windows, Linux y macOS; `publica.yml` hace los paquetes cuando se sube una etiqueta.

## Añadir una entidad sencilla

1. La tabla en `src/schema.sql`.
2. La definición en `rust/core/src/` (con `Entitat::nova` y `camp(...)`) y añadirla a `entitats()`.
3. La entrada en el menú (`rust/ui/src/App.svelte`) o en Listas y opciones (`Ajustos.svelte`).
4. Los textos en `rust/core/lang/app-ca.json` y `app-es.json` (`ent.*`, `ent1.*`, `camp.*`) y la ayuda de la pantalla (`ajuda_pant.e.<entitat>`).
