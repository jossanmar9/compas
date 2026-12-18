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
- **Usuaris**: alta, rols, idioma, activar o desactivar i eliminar, sense quedar-se mai sense administrador/a. **Codi de recuperació** i «He oblidat la contrasenya» (amb el codi o amb el fitxer `recupera-acces`), com a PHP.
- **Còpies de seguretat**: automàtica cada dia i en tancar (si hi ha canvis), manual, desar-ne una on es vulga, carpeta externa amb **xifrat compatible amb PHP** (els mateixos fitxers `.xifrat`), rotació, restaurar de la llista o d'un fitxer i eliminar.
- **Configuració**: dades de l'entitat, tipus i exercici, idioma, logotip, textos dels documents i mòduls.
- **Escola**: alumnat (amb NIA de 6 xifres sense repetir), professorat, tutors legals, cursos (un sol curs actual), períodes d'avaluació, assignatures, aules, grups, horaris i matrícules. **Alta d'alumne** en una sola pantalla (dades, família si és menor i grups), **qualificacions** per grup i període, **horari** de la setmana, **butlletins** per a imprimir o guardar en PDF i **passar de curs**.
- **Economia**: tarifes, domiciliacions (mandats SEPA, amb l'ordre de domiciliació per a imprimir), rebuts amb línies, **generació de rebuts** de quotes de soci i de l'escola (amb descomptes de soci, de germans i propis), cobrar, anul·lar i retornats, **remeses** amb el fitxer XML per al banc (idèntic al de PHP), rebuts per a imprimir i resum econòmic.
- **Loteria**: sorteigs, entregues de paperets (talonaris sencers o solts, sense números repetits), diners per forma de pagament, el que s'ha de pagar a l'administració i participacions per a imprimir.
- **Llibre de caixa**: moviments apuntats i, sense apuntar-los, rebuts cobrats, remeses, loteria i subvencions; saldo inicial, categories pròpies i exportació a CSV.
- **La resta de l'entitat** amb les llistes, fitxes i formularis genèrics: agrupacions i membres, repertori (obres amb les agrupacions que les toquen i número d'arxiu proposat), instruments, cessions i manteniments, uniformes amb existències per talla, junta i reunions, documents amb el fitxer guardat dins de la base de dades, comunicats, subvencions (organismes, requisits, cobraments i despeses imputades), categories d'edat, activitats amb inscripcions i places, llicències, entitats federades i càrrecs de festa.
- Textos en valencià i castellà, amb el vocabulari de cada tipus d'entitat (fallers, esportistes…).

## Com està fet

```text
rust/
  core/        el nucli: base de dades, regles, permisos i textos (sense interfície)
    lang/      ca.json i es.json (els de PHP, fets amb eines/textos-rust.php) i app-*.json (els propis)
    tests/     proves del nucli
  app/         l'app de Tauri: només passa les ordres de la interfície al nucli
  ui/          la interfície (Svelte + TypeScript)
  proves/      compatibilitat.py: PHP i Rust obrin les mateixes dades i les mateixes còpies xifrades
```

- **La base de dades és la mateixa que la de PHP** (`src/schema.sql`, compartit): les dues versions obrin les mateixes dades. Les contrasenyes es guarden igual (bcrypt `$2y$`), i l'ordre alfabètic (`COLLATE ALFA`) i la cerca sense accents funcionen igual.
- **Els textos són els de PHP.** Quan es canvien a `src/lang/`, cal tornar a fer `php eines/textos-rust.php` (el workflow comprova que coincidixen).
- **Les regles són al nucli**, no a la interfície: validacions, permisos i números de soci. La interfície només mostra el que el nucli li dona i els errors que torna (ja traduïts).
- **Entitats genèriques** (`core/src/entitats.rs`): cada taula senzilla (alumnes, grups, aules…) es descriu una vegada (camps, tipus, obligatoris, referències, filtres, llistes filles i validacions pròpies) i la mateixa llista, fitxa i formulari serveixen per a totes. Els mòduls que falten s'afegiran així.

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

1. Les pantalles pròpies que falten: repertori i assistència, documents per a imprimir (contracte de cessió, convocatòries i actes, certificats, RGPD, relació de despeses d'una subvenció, llista d'una activitat), enviament de comunicats i avisos de la pantalla d'inici.
2. Importacions (CSV, ODS, XLSX) i llistats.
3. Android.
4. Quan ho faça tot: passar les proves de la versió PHP, i publicar-la.
