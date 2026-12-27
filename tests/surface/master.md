# What Changes After the Latest Supported Release

The source at `refs/heads/master` compared with `ckan-2.12.2`, by `tests/surface/compare.py`.

## New Actions

- `datastore_sequence_create` of datastore: `if_not_exists`, `last_value`, `name`
- `datastore_sequence_delete` of datastore: `if_exists`, `name`
- `datastore_sequence_next` of datastore: `name`
- `package_reindex`: `id`, `name`

## Actions That Are Gone

- `term_translation_show`: `lang_codes`, `terms`
- `term_translation_update`: `lang_code`, `term`, `term_translation`
- `term_translation_update_many`: `data`

## New Arguments

- `api_token_create`: `created_at`, `id`, `last_access`

## Arguments That Are Gone

- `get_site_user`: `defer_commit`
