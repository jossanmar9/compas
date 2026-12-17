# Compàs en Rust (en construcció)

Versió nova de Compàs feta en **Rust** amb **Tauri**: un sol programa per a Windows, Linux i macOS (i, més avant, Android), sense haver d'instal·lar PHP. **La versió oficial continua sent la de PHP** fins que esta ho faça tot i passe totes les proves.

*Versión nueva de Compàs en Rust con Tauri, todavía en construcción. La versión oficial sigue siendo la de PHP hasta que esta haga todo lo que hace aquella.*

## Què fa ja

- **Configuració inicial**: entitat, tipus d'entitat (amb els seus mòduls i categories d'edat), idioma, administrador/a i codi de recuperació.
- **Obrir les dades de la versió PHP**: una còpia de seguretat (`.db`) o el `compas.db` de la carpeta de dades.
- **Entrada** amb el mateix usuari i contrasenya que a la versió PHP, i bloqueig després de cinc intents fallits.
- **Permisos**: els mateixos rols (administrador, gestió, consulta) i capacitats.
- **Persones**: cerca sense accents, filtres, fitxa, alta (amb avís de possibles duplicats), edició i eliminació.
- **Socis**: número únic que no es torna a donar (ni després d'una baixa o d'esborrar-lo), tipus, alta, baixa i llista.
- Textos en valencià i castellà, amb el vocabulari de cada tipus d'entitat (fallers, esportistes…).

## Com està fet

```text
rust/
  core/        el nucli: base de dades, regles, permisos i textos (sense interfície)
    lang/      ca.json i es.json (els de PHP, fets amb eines/textos-rust.php) i app-*.json (els propis)
    tests/     proves del nucli
  app/         l'app de Tauri: només passa les ordres de la interfície al nucli
  ui/          la interfície (Svelte + TypeScript)
  proves/      compatibilitat.py: PHP i Rust obrin les mateixes dades
```

- **La base de dades és la mateixa que la de PHP** (`src/schema.sql`, compartit): les dues versions obrin les mateixes dades. Les contrasenyes es guarden igual (bcrypt `$2y$`), i l'ordre alfabètic (`COLLATE ALFA`) i la cerca sense accents funcionen igual.
- **Els textos són els de PHP.** Quan es canvien a `src/lang/`, cal tornar a fer `php eines/textos-rust.php` (el workflow comprova que coincidixen).
- **Les regles són al nucli**, no a la interfície: validacions, permisos i números de soci. La interfície només mostra el que el nucli li dona i els errors que torna (ja traduïts).

## Compilar i provar

Cal [Rust](https://rustup.rs), Node 22 i, a Linux, `libwebkit2gtk-4.1-dev`.

```bash
cd rust/ui && npm ci && npm run build        # la interfície (dist/)
cd ../ && cargo test --workspace             # les proves del nucli
python3 rust/proves/compatibilitat.py        # des de l'arrel: PHP ↔ Rust (cal PHP 8.3)
cd rust/app && ../ui/node_modules/.bin/tauri build   # l'app (target/release/bundle)
```

Per a desenvolupar la interfície amb recàrrega automàtica: `npm run dev` a `rust/ui` i, en un altre terminal, `cargo run -p compas-app` a `rust/`. Amb `COMPAS_DADES=/una/carpeta` l'app fa servir eixa carpeta de dades en lloc de la seua.

## Què falta (per ordre)

1. Usuaris i permisos (pantalla), còpies de seguretat i restauració, configuració de l'entitat.
2. Escola (alumnat, professorat, cursos, notes i butlletins).
3. Economia (tarifes, rebuts, remeses SEPA), loteria i llibre de caixa.
4. Agrupacions, repertori, instruments i roba, junta i actes, documents, comunicats, RGPD.
5. Importacions (CSV, ODS, XLSX) i llistats.
6. Android.
7. Quan ho faça tot: passar les proves de la versió PHP, i publicar-la.
