# Compàs 3 (Rust)

El codi de Compàs 3: **Rust** (el nucli, amb SQLite) i **Svelte** (la interfície) dins d'una finestra de **Tauri**, per a Windows, Linux i macOS.

*El código de Compàs 3: Rust (el núcleo, con SQLite) y Svelte (la interfaz) dentro de una ventana de Tauri, para Windows, Linux y macOS.*

```text
core/      el nucli (compas-core): base de dades, regles, permisos, documents i textos
  lang/    ca.json i es.json (exportats de la versió 2 amb eines/textos-rust.php) i app-*.json (els propis de la 3)
  tests/   proves del nucli
app/       l'app de Tauri (compas-app): passa les ordres de la interfície al nucli
ui/        la interfície (Svelte 5 + TypeScript + Vite)
proves/    compatibilitat.py: la versió 2 (PHP) i la 3 obrin les mateixes dades
```

## Compilar i provar

Cal [Rust](https://rustup.rs), Node 22 i, a Linux, `libwebkit2gtk-4.1-dev librsvg2-dev`.

```bash
cd ui && npm ci && npm run build             # la interfície (dist/)
cd .. && cargo run -p compas-app             # l'app
cargo test -p compas-core                    # les proves del nucli
python3 rust/proves/compatibilitat.py        # (des de l'arrel del repositori) versió 2 ↔ 3, cal PHP 8.3
cd app && ../ui/node_modules/.bin/tauri build   # els paquets (target/release/bundle)
```

Amb `COMPAS_DADES=/una/carpeta` l'app fa servir eixa carpeta de dades.

Més detalls a l'[arquitectura](../docs/arquitectura.md) i a la [guia de contribució](../CONTRIBUTING.md).
