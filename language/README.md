# PhoneAI language subsystem

[English specification](../docs/en/LANGUAGE.md) · [Vietnamese specification](../docs/vi/LANGUAGE.md)

The goal is universal language accessibility, not a fixed list of two languages. Documentation locales are separate from runtime locales. Packs can be added without changing OS source.

```
language/
  packs/<BCP47-tag>.json     # starter UI resources
  schema/pack.schema.json  # pack format
  tools/locale_policy.py   # host reference implementation
  tests/test_locale.py     # host tests
```

The starter packs contain four UI messages only. They are draft translations, not complete system localization. Host policy consumes explicit language choices and hypothetical detector observations; no detector, UI renderer, input method, speech engine or native kernel integration exists yet. Additional packs need review and per-capability testing.

Run from the repository root:
```sh
python3 -m unittest discover -s language/tests -v
```
