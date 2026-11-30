# Développement : lire selon la tâche

`AGENTS.md` contient les règles permanentes ; `CLAUDE.md` l'importe sans copie.
État du chantier, points non vérifiés et suite : [`reprise.md`](reprise.md).
Ce guide se consulte à la demande. Le README reste la référence d'utilisation
(démarrage, API, scénarios, déploiement), les ADR celle des décisions.

## Points d'entrée

| Travail | Lire d'abord | Compléter si nécessaire |
|---|---|---|
| API, authentification | `src/api.rs`, `src/security/auth.rs`, `src/api/jobs.rs` | Route concernée dans `docs/openapi.yaml`, `tests/api_security.rs` |
| Baux, état injoignable, remise en file (ADR 0027) | `src/repository/leases/` (`contact`, `sweep`, `restart`, `end`, `view`), `src/repository/irreversible_actions.rs`, `src/jobs/leases/sweeper.rs`, `src/api/leases.rs`, `shared/src/jobs/lease.rs` | `docs/adr/0027-etat-injoignable-et-remise-en-file.md` ; tests (CI) : `lease_*`, `worker_boot`, `irreversible_actions` |
| Worker : contact, accord, arrêt propre (ADR 0027) | `src/workers/agent/mod.rs`, `src/workers/agent/lease_calls.rs`, `src/workers/agent/contact.rs`, `src/jobs/runner/action_gate.rs`, `src/jobs/supervision.rs`, `src/workers/embedded/mod.rs`, `src/workers/embedded/lease_gate.rs` | `src/workers/agent/timing.rs` (tous les délais), `src/workers/agent/startup_purge.rs`, `src/flows/gate_flow_tests.rs`, `client/src/jobs/lease.rs` |
| Événements en temps réel (ADR 0028) | `shared/src/live.rs`, `src/live/` (historique, regroupement), `src/api/events.rs`, `src/plugins/cache.rs` (`invalidate`), `AppState::tool_cache` ; client : `client/src/live/`, `client/src/plugins/settings_form.rs` | `docs/adr/0028-evenements-en-temps-reel.md` ; tests (CI) : `live`, `events`, `live_events_api` |
| Attribution | `src/repository/jobs.rs`, `src/app/domain.rs` | `migrations/`, `src/workers/agent/mod.rs` |
| Transferts, intégrité, publication | `src/api/transfers.rs`, `src/storage.rs` | `src/media.rs`, `src/workers/agent/mod.rs` |
| Variables de script, modèles `{$…}`, exposition par les plugins (ADR 0025, 0026) | `shared/src/script_variables.rs`, `src/flows/header_secrets.rs` (secrets `config.secrets`), `src/repository/flow_samples.rs` (échantillon de métadonnées du dernier job), `src/plugins/highlight.rs`, `src/plugins/highlight/powershell.rs`, `shared/src/exposed_variables.rs`, `shared/src/flows/template_scope.rs` (portée et rendu uniques `{$…}`), `shared/src/flows/legacy_references.rs` (conversion `{{…}}` → `{$…}`), `src/flows/substitution.rs`, `src/flows/variables.rs` (`NodeScope`), `src/flows/node_references.rs`, `shared/src/flows/node_references.rs`, `client/src/flows/template_input.rs` (sélecteur unique), `client/src/flows/variables_form.rs`, `src/plugins/script_requirements.rs`, `src/plugins/exposures.rs`, `client/src/plugins/exposed_variables.rs`, `client/src/libraries/requirements_editor.rs`, `client/src/libraries/rows.rs`, `src/plugins/local/script.rs`, `client/src/libraries/variables_editor.rs`, `client/src/ui/variables_table.rs` | `docs/adr/0025-variables-de-script-et-exposition-par-les-plugins.md` ; tests (CI) : `script_variables`, `template_scope`, `legacy_references`, `node_references` |
| Aperçu et coloration du code d'un script de dépôt | `src/plugins/script_preview.rs`, `src/plugins/highlight.rs`, `client/src/plugins/script_preview.rs` | `shared/src/highlight.rs` ; coloration en direct de l'éditeur : `POST /api/v1/highlight` (`src/api/local.rs`), `client/src/libraries/code_editor.rs` et `client/src/libraries/carried_tokens.rs` (couleurs reportées sur la ligne tapée, testé) (ADR 0030, lot 2) ; tests (CI) : `tests/highlight_api.rs` |
| Essai d'un script sur un worker (ADR 0031) | `src/workers/requests/script_trial.rs`, `src/api/local.rs` (`trial_script`, routes worker `script-trials`), `src/workers/requests/broker.rs` (courtier générique, aussi utilisé par `src/workers/requests/filesystem_browser.rs`), `src/workers/agent/mod.rs` (`respond_to_script_trials`), `shared/src/script_trial.rs` ; interface : `client/src/libraries/script_trial.rs` (état et fonctions pures), `client/src/libraries/script_trial_panel.rs` (panneau « Essai ») | `docs/adr/0031-essai-d-un-script-sur-un-worker.md` ; tests (CI) : `tests/script_trial_api.rs`, tests de `src/workers/requests/script_trial.rs`, de `src/workers/requests/broker.rs` et de `client/src/libraries/script_trial.rs` |
| Suggestions de code dans l'éditeur (ADR 0032 : phase a livrée, lots b1, b2, c1, c2 et c3 écrits) | `client/src/libraries/code_editor.rs`, `client/src/libraries/language_channel.rs` (WebSocket), `client/src/libraries/language_logic.rs` (positions, fusion, état du lien, testés), `client/src/libraries/diagnostic_marks.rs` (soulignement, gouttière, résumé, testés), `client/src/libraries/hover_tip.rs` et `hover_text.rs` (info-bulles, Markdown en texte sûr, testé), `client/src/libraries/typing_pause.rs`, `client/src/libraries/script_rules.rs` (règles de Forgearr, testées) ; canal : `shared/src/language.rs` (messages typés), `src/language/` (`codec`, `protocol`, `session`, `relay`, `launch`, `limit`), `src/api/language.rs` (route WebSocket) | `docs/adr/0032-suggestions-de-code-dans-l-editeur.md` ; tests (CI) : `tests/language_api.rs`, `tests/language_launch.rs`, tests de `src/language/`, de `shared/src/language.rs` et de `client/src/libraries/language_logic.rs` de `client/src/libraries/diagnostic_marks.rs` de `client/src/libraries/hover_text.rs` et de `client/src/libraries/script_rules.rs` |
| Exécution confinée des processus externes (ADR 0034 : phase 1 écrite, aucun appelant migré) | `src/security/confine/` (profil : `shared/src/confinement.rs` ; sous-commande `sandbox-exec` lancée au début de `src/main.rs`) ; futurs appelants : `src/jobs/tool_run.rs`, `src/flows/script_runner.rs`, `src/workers/requests/script_trial.rs` | `docs/adr/0034-execution-confinee.md` ; tests (CI) : `tests/confinement.rs` ; sonde : `scripts/confinement-probe/` |
| Remuxage MKV | `src/media.rs`, `src/workers/agent/mod.rs` | `scripts/scenarios.py` |
| Page HTML et thème (CSS typé) | `frontend/src/lib.rs`, `frontend/src/theme/` | `frontend/README.md` |
| Interface (client Leptos WASM, ADR 0014) | `client/src/` (un dossier par écran), contrat dans `shared/src/` | `docs/adr/0014-client-leptos-wasm.md`, `Dockerfile` |
| Vocabulaire de l'interface (ADR 0033) | `client/src/ui/vocabulary.rs` (libellés partagés, test des termes bannis) | `docs/adr/0033-vocabulaire-de-l-interface.md` ; tests (CI) : `vocabulary::tests` |
| Adresses : onglets et tiroirs (ADR 0035) | `client/src/location.rs` (adresse complète), `client/src/url_state.rs` (`use_tab`, `use_detail_drawer`, `use_create_drawer`, `use_drawer_tab`, `DrawerKind`), `client/src/plugins/inspection.rs` (tiroirs des Extensions), `client/src/route.rs` (`Router`), `client/src/flows/screen.rs` (écran Flux : onglets Flux / Modèles / Scripts), `client/src/libraries/workshop.rs` (écran Atelier), `client/src/libraries/script_origin.rs` (retour de l'éditeur de script au flux), `client/src/ui/page_subnav.rs` | `docs/adr/0035-adresses-onglets-et-tiroirs.md` ; tests (CI) : `location::tests`, `url_state::tests`, `route::tests` |
| Catalogue plugins (sections, propriétaire des blocs, dépendances) | `shared/src/plugins/vocab.rs`, `shared/src/plugins/subcategory.rs` (registre `subcategories.v1.json`, ADR 0023), `src/plugins/mod.rs`, `client/src/plugins/` | `docs/architecture/deux-depots.md`, `src/api/plugins.rs` |
| Store et éléments installés (ADR 0029) | `shared/src/plugins/store.rs`, `shared/src/plugins/store/` (plan, usage), `shared/src/version.rs`, `src/plugins/engine.rs` (dossiers lus par le moteur), `src/plugins/sources.rs` (sources du Store), `src/plugins/installed/` (`files` lecture et empreinte, `freeze` copie figée, `integrity` copies lisibles, `usage` qui se sert de quoi, `availability` tâches retenues par un élément à réparer, `bootstrap` reprise des dépôts, `survey` ce qu'elle veut, `adopt` son inscription, `script_copy` copie modifiable et sa comparaison à l'original, `plan/` plan d'installation et liste du Store, `apply` application du plan, `remove` retrait refusé si un usage existe, `sweep` balayage), `src/api/store.rs` (routes Store et Installations), `src/mcp/tools_plugins.rs` (`list_store`, `plan_installation`, `install_items`, `uninstall_item`), `client/src/plugins/{store,install,uninstall}.rs` (onglet Store, assistant, désinstallation), `src/plugins/local/script.rs` et `script_documents.rs` (script de la collection, installé ou non : ce que l'éditeur ne montre pas est gardé), `src/flows/unknown_blocks.rs`, `src/repository/flow_usage.rs`, `src/repository/store_migration.rs`, `src/repository/installed_items.rs`, `src/repository/settings_origin.rs`, `src/repository/backup.rs` (copie avant 0050) | `docs/adr/0029-store-elements-installes-et-depots.md` ; tests (CI) : `installed`, `installed_items`, `flow_usage`, `store_migration`, `settings_origin`, `database_backup`, `store`, `local_items_api`, `library_script_tests`, `script_tests` ; dans un test d'API, `common::mark_store_migrated` : sans lui, le moteur lit encore les dépôts |
| Paramètres (compte, thème, comptes, clés, système) | `client/src/settings/`, `client/src/theme.rs` | `src/api/system.rs`, `tests/system_status.rs` |
| Journal applicatif (onglet Activité > Journal) | `src/app/logs.rs`, `shared/src/logs.rs`, `client/src/jobs/logs.rs` | `src/main.rs` (écriture `tracing`), `docs/adr/0015-ia-et-mcp.md` ; tests : `cargo test -p forgearr-shared -p forgearr --lib logs` |
| Assistant IA (fournisseurs, connexion OAuth, outils MCP) | `src/ai/` (`provider.rs`, `oauth.rs`, `settings.rs`, `run.rs`, `history.rs`, `preview.rs`, `usage.rs`, `health.rs`, `diagnosis.rs`, `streaming.rs`), `shared/src/ai.rs`, `client/src/ai/` (tiroir, `run.rs`, `history.rs`), `client/src/settings/ai.rs`, `client/src/settings/ai_status.rs`, `client/src/jobs/diagnosis.rs` | `src/mcp/`, `docs/adr/0015-ia-et-mcp.md` ; tests : `cargo test -p forgearr-shared -p forgearr --lib ai` |
| Rôle de l'installation, enrôlement d'un worker | `src/app/instance.rs`, `src/workers/settings.rs`, `src/api/installation.rs` | `src/workers/http.rs`, `src/api/worker_view.rs`, `tests/installation_api.rs`, `tests/worker_setup_only.rs`, `tests/worker_web.rs`, `docs/adr/0011-installation-comptes-et-noeuds.md`, `docs/adr/0016-enrolement-par-approbation.md` |
| Secrets chiffrés, rotation de clé, mot de passe oublié | `src/security/secrets/mod.rs`, `src/security/secrets/rotation.rs`, `src/security/account_admin.rs` | `tests/secret_rotation.rs`, `tests/password_reset.rs`, `docs/adr/0011-installation-comptes-et-noeuds.md` |
| Configuration, TLS | `src/app/config.rs`, `tests/configuration.rs` | `compose.yaml`, `deploy/` ; déploiement dans le README |
| Laboratoire Docker | `src/bin/dev.rs`, `compose.yaml` (un worker, à enrôler depuis http://localhost:3001) | Scénarios du README, `deploy/fixtures.Dockerfile` |
| CI, branches, publication | `docs/adr/0002-flux-git.md` | Workflow concerné dans `.github/workflows/`, `scripts/ci/` |

Un seul crate et un seul binaire, deux modes : central ou worker. Les façades
`instance`, `central`, `execution`, `workers`, `plugins`, `flows`, `storage` et
`security` rendent les responsabilités visibles ; voir
[`architecture/deux-depots.md`](architecture/deux-depots.md) pour les frontières
entre socle et dépôt plugins. Seul le
central accède à SQLite (`/config/flux.db`) ; les workers échangent avec lui par HTTP
(TLS éventuel via le reverse proxy externe).
Les migrations sont embarquées et appliquées au démarrage du central.

Attribution (`claim`, `src/repository/jobs.rs`) : fenêtre horaire du worker, puis places
libres, puis la tâche admissible de plus haute `priority`, la plus ancienne à priorité égale.
Les places viennent de `WorkerSlots` (`shared/src/workers/slots.rs`) : sans `max_cpu_jobs` ni
`max_gpu_jobs`, `max_concurrency` places communes (mode historique) ; sinon places par classe
(GPU à 0 par défaut). La classe d'une tâche (`jobs.resource_class`) est figée à sa création :
GPU si un bloc du flux figé ou de ses flux liés porte `acceleration` = `nvenc` ou `vaapi`
(`shared/src/flows/resources.rs`). Une tâche sans priorité explicite prend
`libraries.default_priority`. Ces colonnes sont lues en SQLx runtime
(`src/repository/resource_slots.rs`), les macros existantes restant inchangées.

Temps réel (ADR 0028), pièges : sur le central, un cache d'outils vient de `AppState::tool_cache()`, jamais de
`ToolCacheManager::new` ; une écriture de la librairie locale passe par `write_local`, une synchronisation de
dépôt par `sync_and_signal`, son ajout et son retrait par `plugins::add_repository` et `delete_repository` (copie
sur disque comprise) ; `notify` suit toujours l'écriture validée.
Client : lire par `live::load`, signaler une écriture de la page par `LiveEvents::touch`, placer saisie et actions
en cours hors des fermetures qui lisent une ressource.

Baux (ADR 0027), pièges : un bail vaut tant que (worker, jeton, époque, `running`) est inscrit, l'échéance
seule ne le retire pas ; toute écriture d'un titulaire passe par `ensure_held` dans sa transaction. Côté
worker, seul `lease_lost` prouve la perte : une erreur réseau n'arrête rien. Un arrêt (`TaskStop`) ne se
déclare jamais en échec. Un nouveau bloc aux effets externes demande l'accord (`ActionGate`) juste avant ;
un nouveau processus externe se lance par `SupervisedChild`, une étape à ne pas couper par `critical`.

## Vérifier selon le changement

- Documentation seule : vérifier liens, chemins et `git diff --check` ; pas de
  build Rust ni de démarrage Docker nécessaire.
- Rust : commandes de référence dans la rubrique « Vérifications Rust » du
  README ; toolchain épinglée dans `rust-toolchain.toml`, dépendances verrouillées.
  Les tests Rust actuels ne nécessitent ni serveur de base externe ni MKVToolNix installé.
- Chaîne média, baux, transferts ou Docker : tests d'intégration Rust de `tests/`
  (`cargo test`, exécutés par la CI). Ils ne prouvent ni la HA ni le
  fonctionnement sur plusieurs machines physiques.
- CI : vérifier le workflow concerné. Le job `docker-build` de `test.yml`
  construit l'image, la charge localement et attend `/health` sans rien publier ;
  l'image `:test` / `:test-<sha12>` n'est construite et poussée qu'à la fusion
  `dev → test` (job `docker-publish`, action `.github/actions/build-image`).
  Sur la PR `test → main`, `main-checks.yml` tire l'image `test-<sha12>` à promouvoir
  et démarre central et worker avec `compose.yaml`, puis enrôle le worker par approbation et
  vérifie qu'il s'enregistre, y compris après redémarrage. Sans changement de code,
  les étapes de `test.yml` sont sautées et le check reste vert ; cela ne constitue
  pas une nouvelle exécution.

## Pièges à consulter pour le remuxage

- `mkvmerge` ne reconnaît pas `--` comme séparateur générique ; passer des chemins
  contrôlés. Garder `--output-charset UTF-8` pour son JSON sous locale minimale.
- Les identifiants de chapitres et les frontières de paquets peuvent changer :
  comparer le contenu et les flux encodés, pas le hash du conteneur remuxé.
- La publication du fichier précède la validation SQL : un crash peut laisser
  des fichiers orphelins. Ne pas ajouter de purge destructive implicite.
- Garder un seul fournisseur rustls : `tls-rustls-no-provider` pour axum-server,
  fournisseur ring via reqwest/SQLx.

## Recherches et contexte

- Commencer par `rg --files` ou `git ls-files`, puis `rg` sur les chemins utiles.
  Les exclusions Git écartent déjà `target/`, `var/`, `.tools/`, `.scenario/`,
  `node_modules/` et les répertoires locaux des agents.
- Éviter les parcours globaux avec `--no-ignore` ou `find .` : `target/` peut
  contenir des milliers de fichiers. Ne pas lire `Cargo.lock` en entier pour
  découvrir les dépendances directes : lire `Cargo.toml` ; cibler le verrou si utile.
- Dans AgentsRoom, lire l'index de mémoire puis uniquement les notes pertinentes.
  Les miroirs, hooks et configurations MCP sont gérés par l'application : ne pas
  les modifier. Leurs règles d'utilisation restent celles de la session.
- Les compétences partagées peuvent contenir des exemples d'autres projets :
  pour la stack et le flux Git, consulter les décisions locales dans les ADR.
