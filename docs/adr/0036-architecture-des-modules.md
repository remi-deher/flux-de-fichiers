# 0036 — Architecture des modules et carte des chemins

Statut : proposé (30 nov. 2026), en attente de validation par l'utilisateur. Complète l'ADR 0005 (conteneur
unique) et l'ADR 0013 (vocabulaire central / worker) ; ne change ni la stack (ADR 0001), ni les crates, ni
aucun comportement.

## Contexte

Le crate `forgearr` compte 50 fichiers à la racine de `src/` et 50 `pub mod` dans `src/lib.rs`. Les « façades »
(`central`, `execution`, `workers`, `security`…) que décrit `docs/developpement.md` n'existent pas dans le code.
Constats mesurés :

- des préfixes miment des dossiers : `worker_*` (6 fichiers), `secret*`, `password*`, `source_publication*`,
  `local_worker`, `job_runner`, `tool*` ;
- six doublons `x.rs` + `x/` : `api`, `worker`, `job_runner`, `local_worker`, `secrets`, `plugins/highlight` ;
- des fichiers trop gros : `ai/mod.rs` (2294 lignes), `flows/contract.rs` (2027), `plugins/sync.rs` (1566),
  `api.rs` (1272), `client/src/flows/mod.rs` (1462), `frontend/src/theme/components.rs` (2177),
  `tests/hardening_api.rs` (1785) ;
- 41 binaires d'intégration à plat dans `tests/`, et des `*_tests.rs` mêlés au code ;
- `shared/src` plat (une trentaine de fichiers) alors que `client/src` est déjà rangé par écran.

## Décision

1. **Un dossier par domaine métier**, pas par couche technique. Les trois crates (`src`, `shared`, `client`)
   emploient les mêmes noms de domaine, pour retrouver un sujet partout au même endroit.
2. **Un seul crate `forgearr`** : on ne le scinde pas en crates. Cela se rediscute après ce rangement.
3. **Douze modules au plus à la racine de `src/`** : `app`, `http`, `security`, `workers`, `jobs`, `flows`,
   `plugins`, `libraries`, `ai`, `mcp`, `live`, `repository`. `main.rs`, `lib.rs` et `bin/dev.rs` restent.
4. **Conventions de nommage.**
   - Un dossier est un nom de domaine ; un fichier est une responsabilité (`lease_sweep.rs`).
   - Plus de `x.rs` à côté de `x/` : un module à dossier s'écrit `x/mod.rs`, et `mod.rs` ne contient que des
     `mod`, des `pub use` et la documentation du module.
   - Un préfixe répété devient un dossier (`worker_http.rs` → `workers/http.rs`).
   - Tests unitaires : `x/tests.rs` ou `x/tests/<sujet>.rs`, jamais `x_tests.rs` à la racine d'un module.
   - Tests d'intégration : un binaire par domaine, `tests/<domaine>/main.rs`, un fichier par sujet.
   - Seuil : au-delà d'environ 600 lignes de code (hors tests), un fichier est scindé par responsabilité.
5. **Factorisation** (règle « zéro boilerplate », 12 nov. 2026), faite dans les lots décrits plus bas et non
   dans les PR de déplacement : un `Router` par domaine, un schéma commun aux courtiers requête/réponse, des
   helpers SQLx communs, et côté client les seuls atomes de `client/src/ui/` consommant les jetons du thème.
6. **Déplacement d'abord, comportement ensuite.** Chaque PR ne fait que déplacer et renommer (`git mv`), garde
   les anciens chemins par un `pub use` temporaire, et met à jour `docs/developpement.md` dans la même PR.

Le dossier `repository/` reste à la racine (il est déjà rangé par agrégat) ; la copie de sécurité de la base y
entre (`repository/backup.rs`) au lieu d'un module `db/` supplémentaire.

## Carte des chemins : `src/`

Les chemins de gauche existent aujourd'hui ; ceux de droite sont la cible. Un chemin non listé ne bouge pas.
La face (central ou worker) de `worker_sessions`, `worker_settings`, `worker_view` et `worker_accounts` se
vérifie dans la PR du lot 2 ; leur dossier cible `workers/` ne change pas.

### `app/` : socle du processus

| Actuel | Cible |
| --- | --- |
| `src/config.rs` | `src/app/config.rs` |
| `src/error.rs` | `src/app/error.rs` |
| `src/version.rs` | `src/app/version.rs` |
| `src/telemetry.rs` | `src/app/telemetry.rs` |
| `src/logs.rs` | `src/app/logs.rs` |
| `src/runtime_settings.rs` | `src/app/runtime_settings.rs` |
| `src/instance.rs` | `src/app/instance.rs` |
| `src/mail.rs` | `src/app/mail.rs` |
| `src/domain.rs` | `src/app/domain.rs` (contenu à ventiler par domaine dans la PR du lot 1) |
| `src/database_backup.rs` | `src/repository/backup.rs` |

### `security/` : identité, secrets, accès

| Actuel | Cible |
| --- | --- |
| `src/auth.rs` | `src/security/auth.rs` |
| `src/web_session.rs` | `src/security/web_session.rs` |
| `src/api_keys.rs` | `src/security/api_keys.rs` |
| `src/opaque_token.rs` | `src/security/opaque_token.rs` |
| `src/password.rs` | `src/security/password.rs` |
| `src/password_reset.rs` | `src/security/password_reset.rs` |
| `src/account_admin.rs` | `src/security/account_admin.rs` |
| `src/net_policy.rs` | `src/security/net_policy.rs` |
| `src/secret_rotation.rs` | `src/security/secrets/rotation.rs` |
| `src/secrets.rs` | `src/security/secrets/mod.rs` |
| `src/secrets/recovery_kit.rs` | `src/security/secrets/recovery_kit.rs` |
| `src/secrets/retired_keys.rs` | `src/security/secrets/retired_keys.rs` |
| `src/confine/` (ADR 0034, ajouté depuis `dev`) | `src/security/confine/` (même contenu, `cfg` conservé) |

### `http/` : routeur et routes (ex `api`)

`src/api.rs` devient `src/http/mod.rs` (assemblage du routeur, états partagés) ; il est ensuite scindé :
`http/router.rs` (assemblage), `http/state.rs` (`AppState`), `http/extract.rs` (extracteurs d'authentification
communs). Chaque `src/api/<x>.rs` devient `src/http/routes/<x>.rs`, avec ces seuls renommages :

| Actuel | Cible |
| --- | --- |
| `src/api/keys.rs` | `src/http/routes/api_keys.rs` |
| `src/api/local.rs` | `src/http/routes/local_items.rs` |
| `src/api/setup.rs` | `src/http/routes/setup.rs` |
| `src/api/events_tests.rs` | `src/http/routes/events/tests.rs` (avec `events.rs` → `events/mod.rs`) |
| `src/api/result_ready_tests.rs` | `src/http/routes/result_ready/tests.rs` (idem) |
| `src/api/transfers_tests.rs` | `src/http/routes/transfers/tests.rs` (idem) |

Les autres routes gardent leur nom : `accounts`, `artifacts`, `auth`, `diagnostics`, `events`, `flow_links`,
`flows`, `installation`, `jobs`, `leases`, `libraries`, `password_reset`, `plugins`, `publications_in_flight`,
`recovery_kit`, `result_ready`, `session`, `source_publication`, `source_recovery`, `source_recovery_remote`,
`store`, `system`, `tool_purge`, `transfers`, `worker_view`. Chacune expose `pub fn routes() -> Router<AppState>`.

### `workers/` : tout ce qui concerne un worker

| Actuel | Cible |
| --- | --- |
| `src/enrollment.rs` | `src/workers/enrollment.rs` |
| `src/central_client.rs` | `src/workers/central_client.rs` |
| `src/worker_accounts.rs` | `src/workers/accounts.rs` |
| `src/worker_http.rs` | `src/workers/http.rs` |
| `src/worker_sessions.rs` | `src/workers/sessions.rs` |
| `src/worker_settings.rs` | `src/workers/settings.rs` |
| `src/worker_view.rs` | `src/workers/view.rs` |
| `src/worker.rs` | `src/workers/agent/mod.rs` (scindé ensuite) |
| `src/worker/contact.rs` | `src/workers/agent/contact.rs` |
| `src/worker/handoff.rs` | `src/workers/agent/handoff.rs` |
| `src/worker/held_tasks.rs` | `src/workers/agent/held_tasks.rs` |
| `src/worker/lease_calls.rs` | `src/workers/agent/lease_calls.rs` |
| `src/worker/lease_calls_tests.rs` | `src/workers/agent/lease_calls_tests.rs` (reste à côté : `lease_calls.rs` le charge par `#[path]`, à régulariser avec la scission de l'agent) |
| `src/worker/local_apply.rs` | `src/workers/agent/local_apply.rs` |
| `src/worker/result_pull.rs` | `src/workers/agent/result_pull.rs` |
| `src/worker/startup_purge.rs` | `src/workers/agent/startup_purge.rs` |
| `src/worker/timing.rs` | `src/workers/agent/timing.rs` |
| `src/local_worker.rs` | `src/workers/embedded/mod.rs` |
| `src/local_worker/lease_gate.rs` | `src/workers/embedded/lease_gate.rs` |
| `src/local_worker/retention.rs` | `src/workers/embedded/retention.rs` |
| `src/hardware_probe.rs` | `src/workers/probe/hardware.rs` |
| `src/software_probe.rs` | `src/workers/probe/software.rs` |
| `src/request_broker.rs` | `src/workers/requests/broker.rs` |
| `src/filesystem_browser.rs` | `src/workers/requests/filesystem_browser.rs` |
| `src/script_trial.rs` | `src/workers/requests/script_trial.rs` |

`agent` désigne la boucle du worker distant, `embedded` le worker intégré au central (vocabulaire de l'ADR 0013).

### `jobs/` : tâches, baux, exécution

| Actuel | Cible |
| --- | --- |
| `src/job_runner.rs` | `src/jobs/runner/mod.rs` |
| `src/job_runner/action_gate.rs` | `src/jobs/runner/action_gate.rs` |
| `src/lease_sweeper.rs` | `src/jobs/leases/sweeper.rs` |
| `src/failure_flow_runner.rs` | `src/jobs/failure_flow.rs` |
| `src/retained.rs` | `src/jobs/retained.rs` |
| `src/supervision.rs` | `src/jobs/supervision.rs` |
| `src/tool_run.rs` | `src/jobs/tool_run.rs` |

### `libraries/` : bibliothèques, médias, transferts, publication

| Actuel | Cible |
| --- | --- |
| `src/library_scan.rs` | `src/libraries/scan.rs` |
| `src/media.rs` | `src/libraries/media.rs` |
| `src/storage.rs` | `src/libraries/storage.rs` |
| `src/worker_transfer.rs` | `src/libraries/transfer.rs` (scindé : source, destination, intégrité) |
| `src/source_publication.rs` | `src/libraries/publication/mod.rs` |
| `src/source_publication_broker.rs` | `src/libraries/publication/broker.rs` |

### `flows/` : moteur de flux

| Actuel | Cible |
| --- | --- |
| `src/flows/mod.rs` | `src/flows/mod.rs` (réduit puis scindé : `engine/`) |
| `src/flows/placement.rs` | `src/flows/engine/placement.rs` |
| `src/flows/publication.rs` | `src/flows/engine/publication.rs` |
| `src/flows/sub_flow.rs` | `src/flows/engine/sub_flow.rs` |
| `src/flows/unknown_blocks.rs` | `src/flows/engine/unknown_blocks.rs` |
| `src/flows/block.rs` | `src/flows/blocks/block.rs` |
| `src/flows/binary_runner.rs` | `src/flows/blocks/binary.rs` |
| `src/flows/http_runner.rs` | `src/flows/blocks/http.rs` |
| `src/flows/script_runner.rs` | `src/flows/blocks/script.rs` |
| `src/flows/script_branch.rs` | `src/flows/blocks/script_branch.rs` |
| `src/flows/condition.rs` | `src/flows/blocks/condition.rs` |
| `src/flows/custom_args.rs` | `src/flows/blocks/custom_args.rs` |
| `src/flows/variables.rs` | `src/flows/variables/scope.rs` |
| `src/flows/substitution.rs` | `src/flows/variables/substitution.rs` |
| `src/flows/node_references.rs` | `src/flows/variables/node_references.rs` |
| `src/flows/deferred_variables.rs` | `src/flows/variables/deferred.rs` |
| `src/flows/header_secrets.rs` | `src/flows/variables/header_secrets.rs` |
| `src/flows/lease_secrets.rs` | `src/flows/variables/lease_secrets.rs` |
| `src/flows/contract.rs` | `src/flows/contract/mod.rs` (scindé par famille de contrat) |
| `src/flows/engine_tests.rs` | `src/flows/tests/engine.rs` |
| `src/flows/gate_flow_tests.rs` | `src/flows/tests/gate.rs` |
| `src/flows/library_script_tests.rs` | `src/flows/tests/library_script.rs` |
| `src/flows/placement_flow_tests.rs` | `src/flows/tests/placement.rs` |
| `src/flows/script_branch_flow_tests.rs` | `src/flows/tests/script_branch.rs` |
| `src/flows/sub_flow_tests.rs` | `src/flows/tests/sub_flow.rs` |
| `src/flows/variables_flow_tests.rs` | `src/flows/tests/variables.rs` |

### `plugins/` : catalogue, Store, moteur de plugins

Le dossier `src/plugins/installed/` (Store, ADR 0029) et `src/plugins/local/` gardent leur contenu et leurs noms.

| Actuel | Cible |
| --- | --- |
| `src/plugins/sources.rs` | `src/plugins/sources/mod.rs` |
| `src/plugins/sync.rs` | `src/plugins/sources/sync/` (scindé : clone, index, vérification, signal) |
| `src/plugins/repository_copy.rs` | `src/plugins/sources/repository_copy.rs` |
| `src/plugins/engine.rs` | `src/plugins/engine/mod.rs` |
| `src/plugins/cache.rs` | `src/plugins/engine/cache.rs` |
| `src/tools_cache.rs` | `src/plugins/tools/cache.rs` |
| `src/plugins/install.rs` | `src/plugins/tools/install.rs` |
| `src/plugins/blocks.rs` | `src/plugins/catalog/blocks.rs` |
| `src/plugins/dependencies.rs` | `src/plugins/catalog/dependencies.rs` |
| `src/plugins/packs.rs` | `src/plugins/catalog/packs.rs` |
| `src/plugins/subcategory.rs` | `src/plugins/catalog/subcategory.rs` |
| `src/plugins/icon.rs` | `src/plugins/catalog/icon.rs` |
| `src/plugins/legacy_ids.rs` | `src/plugins/catalog/legacy_ids.rs` |
| `src/plugins/declared_files.rs` | `src/plugins/catalog/declared_files.rs` |
| `src/plugins/exposures.rs` | `src/plugins/catalog/exposures.rs` |
| `src/plugins/probe.rs` | `src/plugins/catalog/probe.rs` |
| `src/plugins/readiness.rs` | `src/plugins/catalog/readiness.rs` |
| `src/plugins/settings.rs` | `src/plugins/settings/mod.rs` |
| `src/plugins/secret_settings.rs` | `src/plugins/settings/secret.rs` |
| `src/plugins/script_preview.rs` | `src/plugins/scripts/preview.rs` |
| `src/plugins/script_requirements.rs` | `src/plugins/scripts/requirements.rs` |
| `src/plugins/highlight.rs` | `src/plugins/scripts/highlight/mod.rs` |
| `src/plugins/highlight/powershell.rs` | `src/plugins/scripts/highlight/powershell.rs` |
| `src/plugins/local/script_tests.rs` | `src/plugins/local/script/tests.rs` (avec `script.rs` → `script/mod.rs`) |
| `src/plugins/installed/plan/tests/mod.rs` | inchangé |

### `ai/`, `mcp/`, `live/`, `language/`, `repository/`
- `src/language/` (ADR 0032, ajouté depuis `dev`) devient `src/libraries/language/` au lot 3 ; `session_tests.rs` → `session/tests.rs`.

- `src/ai/mod.rs` (2294 lignes) est scindé en `ai/mod.rs` (réexports), `ai/assistant.rs`, `ai/tools.rs`,
  `ai/context.rs` ; les autres fichiers de `ai/` ne bougent pas. Les fichiers exacts se fixent dans la PR du lot 6,
  d'après le contenu réel.
- `src/mcp/`, `src/live/` ne bougent pas : `mcp` est une interface comme `http`, `live` est transverse.
- `src/repository/` ne bouge pas, hors `repository/backup.rs` (ci-dessus). `repository/leases.rs` devient
  `repository/leases/mod.rs`.

## Carte des chemins : `shared/src/`

| Actuel | Cible |
| --- | --- |
| `shared/src/flow_analysis.rs` | `shared/src/flows/analysis.rs` |
| `shared/src/script_variables.rs` | `shared/src/flows/script_variables.rs` |
| `shared/src/exposed_variables.rs` | `shared/src/plugins/exposed_variables.rs` |
| `shared/src/highlight.rs` | `shared/src/libraries/highlight.rs` |
| `shared/src/script_trial.rs` | `shared/src/libraries/script_trial.rs` |
| `shared/src/transfer.rs` | `shared/src/libraries/transfer.rs` |
| `shared/src/libraries.rs` | `shared/src/libraries/mod.rs` |
| `shared/src/accounts.rs` | `shared/src/security/accounts.rs` |
| `shared/src/session.rs` | `shared/src/security/session.rs` |
| `shared/src/system.rs` | `shared/src/system/mod.rs` |
| `shared/src/diagnostics.rs` | `shared/src/system/diagnostics.rs` |
| `shared/src/logs.rs` | `shared/src/system/logs.rs` |
| `shared/src/capabilities.rs` | `shared/src/system/capabilities.rs` |
| `shared/src/version.rs` | `shared/src/system/version.rs` |
| `shared/src/timezone.rs` | `shared/src/system/timezone.rs` |
| `shared/src/flows.rs` | `shared/src/flows/mod.rs` |
| `shared/src/jobs.rs` | `shared/src/jobs/mod.rs` |
| `shared/src/plugins.rs` | `shared/src/plugins/mod.rs` |
| `shared/src/plugins/store.rs` | `shared/src/plugins/store/mod.rs` |
| `shared/src/workers.rs` | `shared/src/workers/mod.rs` |

Restent à plat : `ai`, `app`, `base64`, `brand`, `format`, `live`, `local`, `mcp`, `relay`, `search`.

## Carte des chemins : `client/src/`

Le client est déjà rangé par écran ; on y ajoute des sous-dossiers là où un écran dépasse une quinzaine de
fichiers, et on supprime les doublons `x.rs` + `x/`.

| Actuel | Cible |
| --- | --- |
| `client/src/shell.rs` | `client/src/shell/mod.rs` |
| `client/src/flows/canvas.rs`, `canvas_keys.rs`, `geometry.rs`, `dnd.rs`, `drag.rs`, `pointer.rs` | `client/src/flows/canvas/` (mêmes noms, `canvas.rs` → `mod.rs`) |
| `client/src/flows/editor.rs`, `inspector.rs`, `script_inspector.rs`, `fields.rs`, `palette.rs`, `quick_add.rs` | `client/src/flows/editor/` (`editor.rs` → `mod.rs`) |
| `client/src/flows/template_input.rs`, `variables_form.rs` | `client/src/flows/editor/variables/` |
| `client/src/flows/condition_editor.rs`, `condition_edit.rs` | `client/src/flows/condition/` (`editor.rs`, `edit.rs` ; les deux noms prêtent à confusion, à fusionner ou à distinguer dans la PR) |
| `client/src/libraries/script_editor.rs`, `script_draft.rs`, `scripts.rs`, `code_editor.rs`, `suggestions.rs`, `requirements_editor.rs`, `variables_editor.rs` | `client/src/libraries/scripts/` |
| `client/src/plugins/store.rs`, `install.rs`, `uninstall.rs` | `client/src/plugins/store/` |
| `client/src/plugins/item_detail.rs`, `pack_detail.rs`, `plugin_detail.rs`, `tool_detail.rs`, `repo_detail.rs` | `client/src/plugins/detail/` (préfixe `_detail` retiré) |
| `client/src/settings/ai.rs`, `ai_model.rs`, `ai_oauth.rs`, `ai_status.rs` | `client/src/settings/ai/` (`ai.rs` → `mod.rs`, préfixe `ai_` retiré) |
| `client/src/settings/network.rs`, `network_diagnostics.rs` | `client/src/settings/network/` |

`client/src/ui/` reste la bibliothèque d'atomes : toute nouvelle brique d'écran répétée y est factorisée.

## Carte des chemins : `frontend/src/theme/` et `tests/`

Thème : chaque fichier de plus de 600 lignes est scindé par famille, en miroir de `client/src/ui/`.

| Actuel | Cible |
| --- | --- |
| `frontend/src/theme/components.rs` (2177) | `frontend/src/theme/components/` : un fichier par famille d'atomes (boutons, formulaires, tables, cartes, retours) |
| `frontend/src/theme/graph.rs` (1593) | `frontend/src/theme/graph/` : canevas, nœuds, liens, inspecteur |
| `frontend/src/theme/base.rs` (1375) | `frontend/src/theme/base/` : réinitialisation, disposition, typographie |

Tests d'intégration : un binaire par domaine. `tests/common/` reste partagé (`installation`, `leases`, `store`).

| Domaine (`tests/<domaine>/main.rs`) | Fichiers actuels déplacés dedans |
| --- | --- |
| `security` | `account_management`, `accounts_api`, `api_security`, `hardening_api` (scindé), `password_reset`, `password_reset_mail`, `secret_rotation`, `plugin_secrets_api` |
| `workers` | `worker_boot`, `worker_setup_only`, `worker_web`, `installation_api` |
| `jobs` | `job_repository`, `irreversible_actions`, `lease_compatibility`, `lease_reachability`, `lease_requeue_cleanup`, `lease_single_holder`, `failure_flow_pending`, `resource_slots`, `resource_class_linked_flows`, `artifact_relay`, `api_workflows` |
| `flows` | `flows_api`, `linked_flows`, `script_variables_api`, `script_trial_api` |
| `plugins` | `repositories_api`, `store_migration`, `tool_install_api`, `local_items_api` |
| `libraries` | `libraries_api`, `library_access_modes`, `source_publication_journal`, `central_source_ticket`, `highlight_api` |
| `system` | `api_smoke`, `system_status`, `configuration`, `live_events_api` |

## Ordre des lots

Une PR par lot, vers `dev`, fusion par merge commit (ADR 0002). Vérification sur GitHub CI seulement.

1. `app/` et `security/` (ajout des `pub use` temporaires dans `lib.rs`).
2. `workers/`, puis `jobs/`.
3. `libraries/`, puis `flows/`.
4. `plugins/`, puis `http/` (avec `routes()` par route et `router.rs`).
5. Scission des fichiers au-dessus du seuil : `ai/mod.rs`, `flows/contract.rs`, `plugins/sync.rs`.
6. `shared/`, `client/`, `frontend/`.
7. `tests/` : les noms de binaires changent, donc `scripts/ci/`, `.github/workflows/` et les commandes
   `cargo test --test …` de `docs/developpement.md` sont mis à jour dans la même PR.
8. Factorisation : routes, courtiers, helpers SQLx, enums typés Serde à la place des chaînes magiques ; une PR
   par motif, avec tests.
9. Retrait des `pub use` temporaires ; réécriture du tableau « Points d'entrée » de `docs/developpement.md` et
   suppression de la phrase sur les façades `central`, `execution`, `security` qui n'existent pas.

## Conséquences

- Les chemins cités dans `docs/developpement.md`, `docs/architecture/`, les autres ADR et `scripts/ci/`
  changent : chaque PR les met à jour, sinon la documentation ment.
- L'historique `git blame` reste lisible avec `git mv` seul dans un commit distinct de toute modification.
- Les noms de binaires de test changent : les filtres `cargo test lease_*` de la CI passent à
  `cargo test --test jobs lease`.
- Le risque principal est l'ampleur (environ 154 000 lignes) ; les lots petits et les réexports temporaires le
  bornent.

## Hors périmètre

Scinder `forgearr` en plusieurs crates, changer la stack, modifier le schéma SQL ou l'API publique.
