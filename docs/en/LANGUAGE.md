# Universal language and adaptive localization

Goal: every user can use the OS in their preferred language, including regional, minority, signed and mixed-language communication. This is an open coverage target, not a claim that every language is currently supported. No fixed list in the kernel.

## Independent language preferences

- UI locale: explicit user preference wins; default is a reviewed locale; optional auto-follow only with consent and stable observations. Never flip the entire interface after one foreign-language sentence.
- Interaction locale: respond in the requested language; otherwise adapt to user input with a confidence/margin threshold. Mixed-language input can retain segments and technical terms. Low confidence keeps the last confirmed preference or asks once.
- Speech locale: independently choose ASR and TTS capabilities; never imply a text model supports speech.
- Input locale: keyboard, IME, handwriting and accessibility are separate from displayed text.
- Regional conventions: locale, timezone, calendar, units and numbers are independent, editable settings. Do not infer language from citizenship, location or ethnicity.

Persist explicit choices and consent per profile; allow pin, switch, forget and reset. Auto-detection should be local and minimize retention. Do not store raw conversation solely for language selection.

## Data and pipeline

Use Unicode UTF-8, BCP 47 tags, CLDR versioned locale data and RFC 4647-style fallback. Production canonicalization and validation require a pinned IANA registry and CLDR aliases/likely subtags. The current host fixture is a limited syntax/lookup reference, not a conformant canonicalizer. Preserve script distinctions (e.g. Simplified/Traditional Chinese); no guessing across incompatible scripts.

Stable message IDs → requested locale → matching installed pack → fallback → render. Return resolved locale and missing keys explicitly. Never silently machine-translate safety, recovery, permissions or legal text. Maintain trusted reviewed recovery strings. Pack manifest must include tag, direction, version, provenance, license, digest, minimum ABI and separate capability/test states. Verify signed packages, bounded parsing and atomic rollback before native install.

Text stack: Unicode normalization, grapheme boundaries and line breaking, bidirectional layout, script shaping and font fallback. Research ICU/ICU4X or equivalents and HarfBuzz-compatible shaping with freestanding adaptations; no dependency selected yet. Support RTL and CJK, combining marks, complex Indic scripts, vertical text where useful, emoji and accessibility. Fonts and CLDR data have independent licenses; do not redistribute without review. Sign languages require visual input/output and distinct evaluation, not text translation alone.

## Adaptive flow

Input → language identification (text/audio modality) → confidence + alternatives → preference policy → capability registry → model routing / explicit fallback → result → user correction. The reference policy uses two consecutive high-confidence observations before changing an opted-in conversation locale; manual choice always overrides. UI auto-follow is a separate opt-in. No model may invent capability or infer sensitive identity.

## Coverage reporting

Track each locale independently: registered tag, UI translation coverage, font shaping, IME, ASR, TTS, AI comprehension/generation, translation, accessibility, reviewer and test evidence. Distinguish Draft / Reviewed / Tested / Unsupported. All starter packs are Draft; four message IDs only. Missing capabilities must be disclosed, with a usable alternate language or modality rather than false claims.

References: https://www.rfc-editor.org/rfc/rfc5646 ; https://www.rfc-editor.org/rfc/rfc4647 ; https://www.unicode.org/reports/tr35/ ; https://www.unicode.org/reports/tr9/ ; https://www.unicode.org/reports/tr29/ .

Acceptance: host pack validation, script-aware fallback, manual override, low-confidence stability, mixed-language and RTL shaping, unsupported modality, signed rollback, profile isolation, native UI integration and real multilingual model tests. Only host pack/policy tests exist at this stage; no native or model acceptance.
