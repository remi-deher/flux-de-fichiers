# Page et thème de l'interface

Toute l'interface est le client Leptos compilé en WASM, dans [`client/`](../client)
([ADR 0014](../docs/adr/0014-client-leptos-wasm.md)). Ce crate ne fait que deux choses :

- `src/theme/` : les styles typés (jetons clair/sombre, composants), consolidés par
  `theme::get_all_styles()` ;
- `src/lib.rs` : la page unique `dist/index.html`, avec ces styles et le chargement du module
  `/pkg/flux_client.js`.

Le central sert `dist/index.html` pour toute route d'interface et `dist/pkg/` pour le WASM.
Ces deux sorties sont générées et ne sont pas versionnées : le `Dockerfile` et `npm run dev`
les produisent, `cargo run -p forgearr-frontend` génère la page à la main.

## Jetons de mise en page

Le CSS n'utilise aucune valeur littérale pour ces propriétés (des tests du thème le vérifient) :

- espacements (`padding`, `margin`, `gap`) des écrans Flux, éditeur de script et Catalogue :
  `--space-hair`, `--space-xs`, `--space-1`, `--space-1h`, `--space-2`, `--space-2h`, `--space-3`,
  `--space-4` ;
- tailles de texte : `--font-size-*` ;
- graisses : `--font-weight-medium`, `-semibold`, `-bold` ;
- interlignes : `--line-height-none`, `-tight`, `-snug`, `-normal`.

## Construire

L'image le fait (`Dockerfile`) ; à la main :

```sh
cargo run -p forgearr-frontend
cargo build --release -p forgearr-client --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-name flux_client --out-dir frontend/dist/pkg \
  target/wasm32-unknown-unknown/release/forgearr_client.wasm
```

`wasm-bindgen-cli` doit avoir la version exacte du crate `wasm-bindgen` verrouillé
(`WASM_BINDGEN_VERSION` du `Dockerfile`).
