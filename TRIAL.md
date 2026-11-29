# Mumble personal trial

This is PranshiSharma's experimental fork of [OsirisMedici/Mumble](https://github.com/OsirisMedici/Mumble). It keeps the complete app source and Git history so trial changes can later be proposed upstream through a pull request.

## Current status

The baseline is upstream commit `c4dd3b6545b3c8e1f03d1170467798034cf35a6c`. The first experiment implements two opt-in writing formats in **Clean Dictation**: **Grammar only** and **Work message**. Both use the shared English rules, saved context and examples, and the selected cleanup provider. Profiles start disabled.

- [English rules](ENGLISH_RULES.md) records the full proposed behavior.
- [Formatter prompt](ENGLISH_FORMATTER_PROMPT.txt) is compiled into the native writing-profile pipeline.
- [Acceptance examples](ENGLISH_CASES.json) records expected results for future testing. These are specification examples, not passing runtime tests.
- [Build instructions](BUILD.md) describe the existing app's build process.

The download links inherited from upstream install the existing upstream preview. They do not install an experimental grammar build from this fork.

## Trial boundaries

Develop and publish experiments in `PranshiSharma/Mumble-trial`. Keep `OsirisMedici/Mumble` unchanged during the trial. Preserve original copyright and dependency notices. Do not commit recordings, credentials, personal transcripts, model weights or local evidence.

The trial uses **Mumble Trial**, executable `mumble-trial`, and bundle identifier `com.pranshisharma.mumble.trial`. Its settings/data directory is separate from Mumble. Windows portable mode accepts only the trial's own marker; it does not adopt legacy portable data. Settings, credentials and speech models are not copied from the working app.

## Try the first profiles

Build from this fork using the prerequisites in BUILD.md and Bun:

```sh
bun install
bun run tauri build --bundles app
```

On Apple Silicon, the application bundle is normally in `src-tauri/target/release/bundle/macos/Mumble Trial.app` (or the target-specific directory when passing `--target aarch64-apple-darwin`). Keep it alongside your existing Mumble app. The inherited release workflows and installer scripts target the upstream baseline; do not use them to publish or install this experiment. This change does not provide a Windows installer or establish Windows runtime acceptance.

For text testing without microphone access, launch the built Mac executable:

```sh
"/path/to/Mumble Trial.app/Contents/MacOS/mumble-trial" --profile-settings
```

1. Enable Clean Dictation and select a supported provider/model. Apple Intelligence requires a supported, configured Mac. Other providers use their existing configuration fields.
2. Under **English writing profiles**, enable the profile, choose **Grammar only** or **Work message**, and paste the [starter context](TRIAL_CONTEXT.txt) into **Your context**. Edit the product spelling and preferences for your own writing. The extra formatting reminders improved number-style adherence in this small local model.
3. Add examples such as `Spoken: I has two books. Written: I have two books.` Context and examples are shared by the two formats in this first version, each limited to 4,000 characters.
4. Choose **Save profile**. Preview remains unavailable while changes are unsaved.
5. Enter a short sample (up to 2,000 characters) and choose **Preview profile**. Clear standalone email addresses are formatted locally. Other text makes one request to the selected cleanup provider with the saved context and examples. The preview does not record audio, paste text or save a dictation-history entry.

The `--profile-settings` mode does not initialize recording, recording shortcuts, model managers or paste. Quit the trial and launch it normally for full dictation onboarding. Real microphone, shortcut, cancellation and paste acceptance remain separate checks.

The saved profile can also be exercised with the native CLI:

```sh
"/path/to/Mumble Trial.app/Contents/MacOS/mumble-trial" --preview-writing-profile "I has two books"
```

The result is JSON containing `original`, `output` and `applied`. `applied: false` means the original text was kept. A disabled profile or empty/oversized preview input returns an error.

### Local cleanup provider

For a local trial without API credentials, [Ollama](https://docs.ollama.com/macos) exposes an [OpenAI-compatible local API](https://docs.ollama.com/api/openai-compatibility). The [Qwen3 4B Instruct model](https://ollama.com/library/qwen3:4b-instruct) downloads approximately 2.5 GB. Model quality and speed still need checking on your computer.

On Mac, start the installed Ollama CLI in one terminal:

```sh
OLLAMA_HOST=127.0.0.1:11434 OLLAMA_NO_CLOUD=1 OLLAMA_CONTEXT_LENGTH=8192 OLLAMA_KEEP_ALIVE=60s ollama serve
```

In another terminal, download the local model:

```sh
ollama pull qwen3:4b-instruct
ollama create mumble-writing -f TRIAL.Modelfile
```

Run the create command from this repository. [TRIAL.Modelfile](TRIAL.Modelfile) reuses the same weights with temperature 0, seed 42 and an 8,192-token context window; it is a sampling preset, not a fine-tuned model.

In Mumble Trial choose **Custom**, base URL `http://127.0.0.1:11434/v1`, and model `mumble-writing`. The local endpoint does not require an API key. Keep the server running while previewing. This setup does not register a login service or enable cloud inference.

## Behavior and limits

### Brand dictionary

The opt-in **Brand dictionary** setting is on the Clean Dictation settings page, above English writing profiles. It applies to all final trial transcriptions, including ordinary dictation with Clean Dictation off. Its own text preview is local and does not need a cleanup provider or speech model.

The first curated list supports Blinkit, Amazon, Swiggy, Zomato, Canva, Chalk and Crayon. Known supplied variants include `Somato`, `Carva` and `chokran`. The combined `chokran` variant means `Chalk and Crayon`, as supplied for this trial. Unlisted pronunciations are not guessed.

Common words need context:

| Input                                            | Dictionary result                                |
| ------------------------------------------------ | ------------------------------------------------ |
| Order groceries from blanket                     | Order groceries from Blinkit                     |
| Bring me a blanket                               | Unchanged                                        |
| Create an Instagram post in canvas               | Create an Instagram post in Canva                |
| Paint on the canvas                              | Unchanged                                        |
| Resize the canvas                                | Unchanged                                        |
| Open Canvas                                      | Unchanged because the app is ambiguous           |
| Order groceries from blanket and bring a blanket | Order groceries from Blinkit and bring a blanket |

Quoted text, code, URLs, filenames and addresses are protected. Painting, resizing and learning-platform cues prevent `canvas` from becoming `Canva`. When this dictionary is enabled, its listed names are excluded from the older context-free Custom Words matcher and Whisper decode hints.

The dictionary runs before model cleanup and again at final output. Cleanup is rejected if it changes protected common-word or listed-brand counts, or changes a protected quoted/code/address region. In that case the local dictionary's prepared transcript is kept, which can forgo grammar changes to preserve the words. This is a conservative word-preservation check, not a full semantic validator.

[BRAND_CASES.json](BRAND_CASES.json) contains the acceptance inputs and expected results, not fabricated model outputs. The same saved switch can be tested headlessly:

```sh
"/path/to/Mumble Trial.app/Contents/MacOS/mumble-trial" --preview-brand-dictionary "Order groceries from blanket and bring a blanket"
```

The dictionary starts disabled in fresh and existing settings. Turning it off restores the existing transcription behavior. Brand corrections apply to completed transcripts; this does not retrain the speech recognizer or change its live partial captions.

### Writing profiles

Profiles apply to Clean Dictation only. Ordinary transcription retains the existing local number/email toggles. A successful profile controls contextual numbers itself, so a final blanket conversion cannot change `two books` back to `2 books`.

Clear standalone spoken or written email addresses use the existing local email formatter and bypass the model. This keeps `alex attherate example dot com` as exactly `alex@example.com`, without an unspoken `Email` prefix. Surrounding sentences still use normal cleanup.

For model-based cleanup, missing configuration, provider errors, empty responses and timeouts preserve the exact original transcript. A small conservative check also rejects output that removes all explicit negation or changes an already-written email address. This is not a complete meaning or factual-value validator. Grammar, contextual numbers and emails within sentences depend on the chosen model; the prompt alone does not guarantee correctness. Non-English text is instructed to remain unchanged.

Writing profiles have a 30-second cleanup deadline to allow local model startup. The existing custom-prompt cleanup path retains its five-second deadline.

The profile replaces the legacy custom cleanup prompt while enabled. Turning it off restores the selected custom prompt. Context and examples are stored locally with trial settings and sent with model-based preview/cleanup requests to the provider you select. No provider credentials are supplied by this repository.

## Observed checks on 29 November 2026

- Apple Silicon app build, code-signature verification, frontend build, lint, formatting, keyboard tests and settings tests passed. The final native suite passed 309 tests, including brand context, protected-word cleanup fallback, legacy Custom Words isolation, native command registration and standalone-email regressions. Clippy completed with warnings.
- The packaged app opened in text-preview mode without Microphone or Accessibility prompts. Profile saving, both format selections, restart persistence, provider persistence, unsaved-preview gating, original-text fallback and blank/oversized input rejection were exercised in the real native app.
- Ten selected Grammar only cases ran through the native cleanup command with the local `mumble-writing` preset and starter context. Five matched their specification exactly; five omitted the final period. Grammar, covered number forms, OTP leading zeros, negation and email content were correct in these samples. This is **not** a passing result for the full 75-case specification.
- Three longer Work message samples corrected grammar, retained negation, used `Mumble` from context, formatted `25` and `₹20,000`, and converted a spoken email. One initial `hi` remained lowercase. Capitalization and sentence-ending punctuation still need improvement.
- Additional packaged checks returned exactly `alex@example.com` for a bare spoken address, preserved `one@example.com`, and converted `I have 2 books` to `I have two books.` The standalone address was also verified through the native preview UI after fixing an unwanted `Email` prefix from the model.
- The installed brand dictionary passed all 36 exact [brand acceptance cases](BRAND_CASES.json). Six additional native writing-profile previews through the local cleanup model retained the required brands and ordinary words. These checks cover word preservation, not all grammar or semantic accuracy.
- The native dictionary UI was exercised for enable/disable, preview invalidation, correction rules and saved-switch persistence after restart. Existing settings defaulted off before explicit enabling.
- Two generated-speech WAVs were transcribed through the same local Whisper base.en Q8 model before and after the dictionary change. The ordinary sample remained exactly `Bring me a blanket, paint on the canvas, resize the canvas, buy a blanket from Amazon.` The brand sample changed from `Order groceries from blanket and bring a blanket. Create an Instagram post in Canvas.` to `Order groceries from Blinkit and bring a blanket. Create an Instagram post in Canva.` This is generated-speech evidence, not acceptance of a real microphone or the user's accent.
- Windows native trial builds, live microphone capture, recording shortcuts, cancellation and paste acceptance remain pending. No trial release or upstream PR has been created.

## Implementation and acceptance

1. Inspect the current native formatting pipeline and optional Clean Dictation flow before changing behavior. Keep dictated text separate from executable instructions.
2. Add opt-in English grammar and contextual-number formatting. Preserve existing output when the trial is disabled. Preserve the original transcript if formatting fails or its meaning is uncertain.
3. Follow the priority order in ENGLISH_RULES.md. Protect email addresses, URLs, names, code, identifiers, negatives, approximate values and the speaker's certainty.
4. Use ENGLISH_CASES.json as the initial specification. Add tests that invoke the real implementation. Compare the raw transcript and formatted result; do not treat the expected examples as actual output.
5. Check normal recording, cancellation, repeated dictation, shortcut conflicts, settings persistence and paste into a normal text field. Test the real packaged app on Mac and Windows separately from browser mocks.
6. Run the repository's relevant lint, formatting, build and native checks. Record source revisions, observed results and unresolved failures.
7. Review successful examples and failures together. Create an upstream PR only after the trial is accepted. No upstream PR is part of this setup.

The prompt cannot guarantee grammar correction or preserve every possible meaning. Review the trial output before accepting it. Configure providers locally; this repository contains no API credentials, model weights or personal transcripts.
