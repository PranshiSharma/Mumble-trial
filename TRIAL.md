# Mumble personal trial

This is PranshiSharma's experimental fork of [OsirisMedici/Mumble](https://github.com/OsirisMedici/Mumble). It keeps the complete app source and Git history so trial changes can later be proposed upstream through a pull request.

## Current status

The app source is copied from upstream commit `c4dd3b6545b3c8e1f03d1170467798034cf35a6c`. This setup adds the proposed English rules, a prompt and acceptance examples. The new grammar and contextual-number behavior is **not implemented yet**. The existing app behavior remains the baseline.

- [English rules](ENGLISH_RULES.md) records the full proposed behavior.
- [Formatter prompt](ENGLISH_FORMATTER_PROMPT.txt) is ready for a future formatter to consume.
- [Acceptance examples](ENGLISH_CASES.json) records expected results for future testing. These are specification examples, not passing runtime tests.
- [Build instructions](BUILD.md) describe the existing app's build process.

The download links inherited from upstream install the existing upstream preview. They do not install an experimental grammar build from this fork.

## Trial boundaries

Develop and publish experiments in `PranshiSharma/Mumble-trial`. Keep `OsirisMedici/Mumble` unchanged during the trial. Preserve original copyright and dependency notices. Do not commit recordings, credentials, personal transcripts, model weights or local evidence.

Before installing an experimental build, give it a separate visible name, bundle identifier and settings/data directory so testing can coexist with the installed Mumble app. Do not overwrite the working app or silently migrate its settings and models. This isolation is planned work, not a change made by this repository setup.

## Implementation and acceptance

1. Inspect the current native formatting pipeline and optional Clean Dictation flow before changing behavior. Keep dictated text separate from executable instructions.
2. Add opt-in English grammar and contextual-number formatting. Preserve existing output when the trial is disabled. Preserve the original transcript if formatting fails or its meaning is uncertain.
3. Follow the priority order in ENGLISH_RULES.md. Protect email addresses, URLs, names, code, identifiers, negatives, approximate values and the speaker's certainty.
4. Use ENGLISH_CASES.json as the initial specification. Add tests that invoke the real implementation. Compare the raw transcript and formatted result; do not treat the expected examples as actual output.
5. Check normal recording, cancellation, repeated dictation, shortcut conflicts, settings persistence and paste into a normal text field. Test the real packaged app on Mac and Windows separately from browser mocks.
6. Run the repository's relevant lint, formatting, build and native checks. Record source revisions, observed results and unresolved failures.
7. Review successful examples and failures together. Create an upstream PR only after the trial is accepted. No upstream PR is part of this setup.

A proposed prompt cannot by itself guarantee grammar correction. Implementation must choose a suitable local or explicitly configured provider, handle its errors, and preserve the existing privacy choices. No provider, model or API key is configured by this setup.
