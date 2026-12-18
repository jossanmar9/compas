# Arquitectura de Compàs

*Valencià · [Castellano](arquitectura.es.md)*

Compàs 3 és un programa d'escriptori fet en **Rust** i **Svelte** dins d'una finestra de **Tauri**. No té servidor ni obri cap port: la interfície parla amb el nucli per les ordres de Tauri (IPC), dins del mateix programa.

## Peces

```text
rust/
  core/        el nucli (compas-core): base de dades, regles, permisos, documents i textos. Sense interfície.
    lang/      ca.json i es.json (els textos, exportats de la versió 2 amb eines/textos-rust.php) i app-*.json (els propis de la 3)
    tests/     proves del nucli
  app/         l'app de Tauri (compas-app): només passa les ordres de la interfície al nucli
  ui/          la interfície (Svelte 5 + TypeScript + Vite)
  proves/      compatibilitat.py: la versió 2 (PHP) i la 3 obrin les mateixes dades i les mateixes còpies xifrades
src/schema.sql l'esquema de la base de dades, compartit amb la versió 2
eines/         captures dels manuals (captures.py), PDF (pdf.sh), web (web.php) i entitat gran de prova
docs/          manuals, guies i captures (imatges/)
app/ src/ launcher/  la versió 2 (PHP), que es conserva per a les proves de compatibilitat
```

## El nucli (`rust/core`)

Una struct `Compas` té la connexió SQLite oberta, l'usuari que ha entrat i els textos. Totes les operacions són mètodes de `Compas` i **comproven els permisos** al principi (`self.requereix("economia.edit")`): la interfície no decidix res.

| Mòdul | Què fa |
|---|---|
| `db.rs` | Obri la base de dades, la funció `CLAU()` i l'ordre `COLLATE ALFA` (alfabètic sense accents), i posa al dia l'esquema (taules i columnes que falten) sense tocar el `user_version` de la versió 2. |
| `entitats.rs` | **Entitats genèriques**: cada taula senzilla es descriu una vegada (camps, tipus, obligatoris, referències, filtres, llistes filles i validacions) i la mateixa llista, fitxa i formulari serveixen per a totes. |
| `persones.rs`, `socis.rs` | Persones (cerca sense accents, duplicats, majors d'edat) i socis (número únic que no es torna a donar). |
| `escola.rs` | Cursos, grups, horaris, matrícules, alta d'alumne, notes, butlletins i pas de curs. |
| `economia.rs` | Tarifes, rebuts, descomptes, domiciliacions, remeses i el fitxer SEPA (pain.008). |
| `banc.rs` | Lectura de fitxers del banc (Norma 43, camt.053, camt.054, pain.002), conciliació amb el llibre de caixa i rebuts retornats. |
| `caixa.rs`, `pressupost.rs` | Llibre de caixa (moviments apuntats i els que es calculen: rebuts, remeses, loteria, subvencions), pressupost i evolució per anys. |
| `loteria.rs` | Sorteigs, talonaris, entregues (i desfer-les) i liquidació. |
| `associacio.rs`, `pagines.rs` | Agrupacions, instruments, uniformes, junta, activitats, subvencions, documents i les pantalles pròpies (inici, junta, repertori, comunicats…). |
| `documents.rs`, `informes.rs` | Documents per a imprimir (certificats, actes, contractes, butlletins…) i llistats; es generen com a blocs que la interfície pinta. |
| `importacio.rs`, `fulls.rs`, `xlsx.rs` | Importar des d'Excel, LibreOffice o CSV i fer fulls d'Excel. |
| `cerca.rs` | Cerca general i primers passos. |
| `rgpd.rs` | Exportar les dades d'una persona i anonimitzar. |
| `copies.rs`, `xifrat.rs` | Còpies de seguretat (`VACUUM INTO`), rotació, carpeta externa i xifrat compatible amb la versió 2. |
| `usuaris.rs` | Comptes, rols, entrada, bloqueig i recuperació de l'accés. |
| `textos.rs` | Els textos en valencià i castellà amb el vocabulari de cada tipus d'entitat. |

Els errors (`Error`) ja porten el missatge traduït i, si és d'un camp, quin camp.

## L'app (`rust/app`)

Cada ordre de Tauri (`#[tauri::command]`) bloqueja el `Compas` (un `Mutex`), crida el nucli i torna el resultat en JSON. Les dades són a la carpeta de dades de l'usuari (`app_data_dir`) o a la que diga `COMPAS_DADES`. En tancar la finestra es fa la còpia de tancament.

## La interfície (`rust/ui`)

- **Svelte 5** amb runes (`$state`, `$derived`, `$effect`) i TypeScript.
- `lib/api.ts`: els tipus i una funció per cada ordre del nucli.
- `lib/rutes.svelte.ts`: rutes amb el `#` de l'adreça (`#/persona?id=12`), perquè Arrere funcione.
- `lib/i18n.svelte.ts`: els textos (els dona el nucli) i les dates i imports en format local.
- `lib/validacio.ts`: els avisos dels formularis en l'idioma de Compàs.
- `pages/`: una pàgina per pantalla; `Llista`, `Fila` i `FilaForm` serveixen per a totes les entitats genèriques.
- `components/`: la cerca general, l'ajuda, les gràfiques, els camps…
- La lletra és Atkinson Hyperlegible Next (inclosa, sense Internet). Mode clar i fosc segons el sistema.

## Model de dades

SQLite, en un sol fitxer `compas.db`. L'esquema és `src/schema.sql`, el mateix de la versió 2, de manera que les dues versions obrin les mateixes dades; la 3 hi afig el que necessita (per exemple, la taula `pressupostos`).

- **Persones** és la taula central: socis, alumnes, professors, membres, tutories, mandats, rebuts, cessions… hi apunten amb `persona_id`.
- Res amb historial s'esborra: les baixes canvien l'estat i posen la data.
- Els documents de l'entitat es guarden dins (`document_fitxers`), i per tant en les còpies.
- La configuració és en la taula `config` (clau-valor).
- L'`auditoria` apunta qui ha fet cada cosa.

## Seguretat

- Cap port obert ni cap connexió a Internet. La política de contingut de la finestra (CSP) només deixa carregar el que va dins del programa.
- Contrasenyes amb bcrypt (compatibles amb la versió 2), bloqueig després de cinc intents fallits i codi de recuperació guardat amb hash.
- Permisos al nucli per a cada operació; el rol consultor no veu imports ni IBAN.
- Còpies externes xifrades amb XChaCha20-Poly1305 i clau derivada amb Argon2id.
- Consultes SQL sempre amb paràmetres.

## Proves

- `cargo test -p compas-core`: proves del nucli (persones, socis, escola, economia, remeses, banc, pressupost, protecció de dades, importació, documents…).
- `python3 rust/proves/compatibilitat.py`: la versió 2 i la 3 obrin les mateixes dades, fan els mateixos documents i CSV i llegixen les mateixes còpies xifrades.
- `npm run check` a `rust/ui`: tipus de la interfície.
- GitHub Actions (`rust.yml`) ho passa tot i compila l'app per a Windows, Linux i macOS; `publica.yml` fa els paquets quan es puja una etiqueta.

## Afegir una entitat senzilla

1. La taula a `src/schema.sql`.
2. La definició a `rust/core/src/` (amb `Entitat::nova` i `camp(...)`) i afegir-la a `entitats()`.
3. L'entrada al menú (`rust/ui/src/App.svelte`) o a Llistes i opcions (`Ajustos.svelte`).
4. Els textos a `rust/core/lang/app-ca.json` i `app-es.json` (`ent.*`, `ent1.*`, `camp.*`) i l'ajuda de la pantalla (`ajuda_pant.e.<entitat>`).
