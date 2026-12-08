# Documentation locales

- [English — canonical documentation](en/README.md)
- [Tiếng Việt](vi/README.md)

## Localization policy

- Default repository README and engineering roadmap: English.
- Localized README: `README.<locale>.md`; localized documents: `docs/<locale>/`.
- Use one prose language per document; language selectors, identifiers, acronyms, code and source titles are exceptions.
- English specifications are authoritative for implementation. Update English first, then translate; preserve acceptance criteria, evidence status, API names and links.
- Missing translations link to the English source explicitly; do not publish machine-generated placeholders or mixed-language pages as complete translations.
- New locales use BCP 47 language tags. Future runtime localization must use stable message IDs, locale resources and fallback rather than embedding translated strings in system logic; no runtime i18n has been implemented yet.

Current coverage: all technical specifications in English; Vietnamese product README, documentation index and four product specifications. The remaining technical translations are pending.
