# Compàs 3 (Rust)

El codi de Compàs 3: **Rust** (el nucli, amb SQLite) i **Svelte** (la interfície) dins d'una finestra de **Tauri**, per a Windows, Linux i macOS.

*El código de Compàs 3: Rust (el núcleo, con SQLite) y Svelte (la interfaz) dentro de una ventana de Tauri, para Windows, Linux y macOS.*

```text
core/      el nucli (compas-core): base de dades, regles, permisos, documents i textos
  esquema.sql  l'esquema de la base de dades (el mateix de la versió 2: les seues dades s'obrin sense convertir-les)
  lang/    ca.json i es.json (els textos comuns, que venen de la versió 2) i app-*.json (els de l'app)
  tests/   proves del nucli
app/       l'app de Tauri (compas-app): passa les ordres de la interfície al nucli
ui/        la interfície (Svelte 5 + TypeScript + Vite)
```

## Compilar i provar

Cal [Rust](https://rustup.rs), Node 22 i, a Linux, `libwebkit2gtk-4.1-dev librsvg2-dev`.

```bash
cd ui && npm ci && npm run build             # la interfície (dist/)
cd .. && cargo run -p compas-app             # l'app
cargo test -p compas-core                    # les proves del nucli
cd app && ../ui/node_modules/.bin/tauri build   # els paquets (target/release/bundle)
```

Amb `COMPAS_DADES=/una/carpeta` l'app fa servir eixa carpeta de dades.

Més detalls a l'[arquitectura](../docs/arquitectura.md) i a la [guia de contribució](../CONTRIBUTING.md).
