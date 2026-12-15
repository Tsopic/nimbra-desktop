# Desktop changes

Read [the contributor guide](CONTRIBUTING.md) and [README](README.md) before editing.

## App translations

- Translate every new or changed user-facing message in every supported language in the same change. This includes platform-specific UI, errors, and text edits that keep the same key.
- Use the folders under `locales/` as the language list. Keep Fluent keys, variables, terms and selectors consistent. Follow local terminology and plural rules. Rename or remove keys in all locales together.
- Check the changed keys directly in every locale. English fallback can mask missing messages, and coverage counts cannot detect stale wording.
- Run `scripts/i18n-coverage.py` and include the refreshed table in [CONTRIBUTING.md](CONTRIBUTING.md#translations). Run `cargo test --locked --bin nimbra i18n::tests` before submitting.
