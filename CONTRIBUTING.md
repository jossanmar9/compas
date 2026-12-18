# Col·laborar amb Compàs

*Valencià · [Castellano](#castellano)*

Compàs és programari lliure per a associacions. Pots ajudar provant-lo, explicant una necessitat real, corregint documentació o traduccions, o enviant canvis de codi. Pots escriure en valencià o castellà; no cal saber programar per a participar.

## Provar el programa

Baixa l'[última versió publicada](https://github.com/jossanmar9/compas/releases/latest) per a Windows, Linux o macOS. Per a fer proves, utilitza una carpeta de dades a banda (`COMPAS_DADES`) i dades inventades. Consulta la [guia d'instal·lació](docs/guia-installacio.md) i el [manual d'usuari](docs/manual-usuari.md).

No utilitzes dades reals de socis, menors o comptes bancaris per a reproduir una errada o preparar captures. No adjuntes bases de dades, còpies de seguretat, documents de l'entitat, contrasenyes ni codis de recuperació.

## Errors, propostes i nous tipus d'entitat

Busca primer si ja hi ha una [incidència](https://github.com/jossanmar9/compas/issues) sobre el mateix tema. Si no, [tria el formulari adequat](https://github.com/jossanmar9/compas/issues/new/choose):

- **He trobat una errada**: indica la versió, el sistema operatiu, el tipus d'entitat, els passos per a reproduir-la, què ha passat i què esperaves. Afig només captures o missatges revisats i sense dades personals.
- **Tinc una proposta**: explica la tasca que necessites fer i com la resols ara. Un exemple inventat ajuda més que una llista de botons.
- **Nou tipus d'entitat**: explica què fa l'associació, els noms que utilitza, els mòduls que necessita i quan comença l'exercici. Si un tipus existent ja et serveix parcialment, indica quin.

Per a una vulnerabilitat, **no òbrigues una incidència pública**: segueix [SECURITY.md](SECURITY.md).

## Preparar l'entorn de desenvolupament

Compàs 3 està fet en Rust (el nucli) i Svelte (la interfície) dins de Tauri. Cal:

- Git, [Rust](https://rustup.rs) estable i Node 22.
- A Linux, les biblioteques de Tauri: `libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev`.
- Per a les proves de compatibilitat amb la versió 2: PHP 8.3 amb `pdo_sqlite`, `mbstring` i `sodium`, i Python 3.10 o posterior.

Fes un *fork* del repositori, clona'l i crea una branca:

```sh
git switch -c millora/descripcio-del-canvi
cd rust/ui && npm ci && npm run build
cd .. && cargo run -p compas-app
```

Per a provar-lo amb una carpeta de dades a banda, posa `COMPAS_DADES=/una/carpeta` abans de `cargo run`. Per a treballar en la interfície amb recàrrega automàtica, `npm run dev` a `rust/ui` i, en un altre terminal, `cargo run -p compas-app` a `rust/`.

L'[arquitectura](docs/arquitectura.md) explica l'organització del codi: el nucli és a `rust/core/src`, la interfície a `rust/ui/src`, l'esquema a `src/schema.sql` i els textos propis de la versió 3 a `rust/core/lang/app-ca.json` i `app-es.json`.

## Executar les comprovacions

```sh
cd rust/ui && npm run check                                  # tipus de la interfície
cd .. && cargo clippy --all-targets -- -D warnings           # avisos del nucli i l'app
cargo test -p compas-core                                    # proves del nucli
cd .. && python3 rust/proves/compatibilitat.py               # les dades són les mateixes que les de la versió 2
```

Si canvies pantalles, torna a fer les captures dels manuals amb `python3 eines/captures.py` (només a Linux, amb Xvfb; vegeu les instruccions del fitxer). Si canvies la web, genera-la amb `php eines/web.php _site` i comprova les dues llengües i les pantalles menudes. La web i els PDF generats no es guarden a Git.

## Enviar una pull request

Per a canvis grans, comenta primer la proposta en una incidència. Per a una correcció menuda pots enviar directament una PR.

1. Mantín cada PR centrada en un problema o una millora i explica el comportament abans i després. Enllaça la incidència si n'hi ha.
2. Respecta l'estil del codi existent. Actualitza els textos en valencià i castellà i la documentació afectada.
3. Si canvies lògica, afig o adapta proves que comproven el comportament, especialment en rebuts, SEPA, permisos, migracions i còpies. Els canvis de documentació o d'imatges no necessiten proves noves.
4. Indica les comprovacions executades i qualsevol limitació. Si canvies pantalles, afig captures amb dades d'exemple.
5. Revisa que no puges dades personals, secrets, paquets compilats ni fitxers generats. Envia la PR contra `main` i atén els resultats de GitHub Actions i la revisió.

No cal canviar la versió ni crear etiquetes per a una contribució: la publicació la prepara el mantenidor. Les contribucions s'integren sota la llicència [AGPL-3.0-or-later](LICENSE) del projecte; inclou només materials que tingues dret a compartir. Si has fet servir IA, explica'n l'ús i revisa el resultat abans d'enviar-lo.

## Castellano

### Colaborar con Compàs

Compàs es software libre para asociaciones. Puedes ayudar probándolo, explicando una necesidad real, corrigiendo documentación o traducciones, o enviando cambios de código. Puedes escribir en valenciano o castellano; no hace falta saber programar para participar.

### Probar el programa

Descarga la [última versión publicada](https://github.com/jossanmar9/compas/releases/latest) para Windows, Linux o macOS. Para hacer pruebas, usa una carpeta de datos aparte (`COMPAS_DADES`) y datos inventados. Consulta la [guía de instalación](docs/guia-instalacion.md) y el [manual de usuario](docs/manual-usuario.md).

No uses datos reales de socios, menores o cuentas bancarias para reproducir un error o preparar capturas. No adjuntes bases de datos, copias de seguridad, documentos de la entidad, contraseñas ni códigos de recuperación.

### Errores, propuestas y nuevos tipos de entidad

Busca primero si ya hay una [incidencia](https://github.com/jossanmar9/compas/issues) sobre el mismo tema. Si no, [elige el formulario adecuado](https://github.com/jossanmar9/compas/issues/new/choose):

- **He encontrado un error**: indica la versión, el sistema operativo, el tipo de entidad, los pasos para reproducirlo, qué ha pasado y qué esperabas. Añade solo capturas o mensajes revisados y sin datos personales.
- **Tengo una propuesta**: explica la tarea que necesitas hacer y cómo la resuelves ahora. Un ejemplo inventado ayuda más que una lista de botones.
- **Nuevo tipo de entidad**: explica qué hace la asociación, los nombres que usa, los módulos que necesita y cuándo empieza el ejercicio. Si un tipo existente ya te sirve en parte, indica cuál.

Para una vulnerabilidad, **no abras una incidencia pública**: sigue [SECURITY.md](SECURITY.md#seguridad-de-compàs).

### Preparar el entorno de desarrollo

Compàs 3 está hecho en Rust (el núcleo) y Svelte (la interfaz) dentro de Tauri. Hace falta:

- Git, [Rust](https://rustup.rs) estable y Node 22.
- En Linux, las bibliotecas de Tauri: `libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev`.
- Para las pruebas de compatibilidad con la versión 2: PHP 8.3 con `pdo_sqlite`, `mbstring` y `sodium`, y Python 3.10 o posterior.

Haz un *fork* del repositorio, clónalo y crea una rama:

```sh
git switch -c millora/descripcion-del-cambio
cd rust/ui && npm ci && npm run build
cd .. && cargo run -p compas-app
```

Para probarlo con una carpeta de datos aparte, pon `COMPAS_DADES=/una/carpeta` antes de `cargo run`. Para trabajar en la interfaz con recarga automática, `npm run dev` en `rust/ui` y, en otro terminal, `cargo run -p compas-app` en `rust/`.

La [arquitectura](docs/arquitectura.es.md) explica la organización del código: el núcleo está en `rust/core/src`, la interfaz en `rust/ui/src`, el esquema en `src/schema.sql` y los textos propios de la versión 3 en `rust/core/lang/app-ca.json` y `app-es.json`.

### Ejecutar las comprobaciones

```sh
cd rust/ui && npm run check                                  # tipos de la interfaz
cd .. && cargo clippy --all-targets -- -D warnings           # avisos del núcleo y la app
cargo test -p compas-core                                    # pruebas del núcleo
cd .. && python3 rust/proves/compatibilitat.py               # los datos son los mismos que los de la versión 2
```

Si cambias pantallas, vuelve a hacer las capturas de los manuales con `python3 eines/captures.py` (solo en Linux, con Xvfb; ver las instrucciones del archivo). Si cambias la web, genérala con `php eines/web.php _site` y comprueba las dos lenguas y las pantallas pequeñas. La web y los PDF generados no se guardan en Git.

### Enviar una pull request

Para cambios grandes, comenta primero la propuesta en una incidencia. Para una corrección pequeña puedes enviar directamente una PR.

1. Mantén cada PR centrada en un problema o una mejora y explica el comportamiento antes y después. Enlaza la incidencia si la hay.
2. Respeta el estilo del código existente. Actualiza los textos en valenciano y castellano y la documentación afectada.
3. Si cambias lógica, añade o adapta pruebas que comprueben el comportamiento, especialmente en recibos, SEPA, permisos, migraciones y copias. Los cambios de documentación o de imágenes no necesitan pruebas nuevas.
4. Indica las comprobaciones ejecutadas y cualquier limitación. Si cambias pantallas, añade capturas con datos de ejemplo.
5. Revisa que no subes datos personales, secretos, paquetes compilados ni ficheros generados. Envía la PR contra `main` y atiende los resultados de GitHub Actions y la revisión.

No hace falta cambiar la versión ni crear etiquetas para una contribución: la publicación la prepara el mantenedor. Las contribuciones se integran bajo la licencia [AGPL-3.0-or-later](LICENSE) del proyecto; incluye solo materiales que tengas derecho a compartir. Si has usado IA, explica su uso y revisa el resultado antes de enviarlo.
