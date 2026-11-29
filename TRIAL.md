# Mumble personal trial

This is PranshiSharma's experimental fork of [OsirisMedici/Mumble](https://github.com/OsirisMedici/Mumble). It keeps the complete app source and Git history so trial changes can later be proposed upstream through a pull request.

## Current status

The baseline is upstream commit `c4dd3b6545b3c8e1f03d1170467798034cf35a6c`. The trial implements two opt-in writing formats in the **Clean Dictation** settings: **Grammar only** and **Work message**. Both use the shared English rules, saved context and examples, and the selected cleanup provider. Profiles start disabled. With Clean Dictation enabled, an enabled profile now also formats regular dictation, including the user's existing Fn shortcut. Select Grammar only for minimal grammar and punctuation correction; turn the profile off to restore ordinary raw dictation.

- [English rules](ENGLISH_RULES.md) records the full proposed behavior.
- [Formatter prompt](ENGLISH_FORMATTER_PROMPT.txt) and [punctuation instructions](ENGLISH_PUNCTUATION_PROMPT.txt) are compiled into the native writing-profile pipeline.
- [Grammar and punctuation rules](ENGLISH_GRAMMAR_PUNCTUATION.md) records the sourced rules, app policies and preservation limits.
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
OLLAMA_HOST=127.0.0.1:11434 OLLAMA_NO_CLOUD=1 OLLAMA_CONTEXT_LENGTH=8192 OLLAMA_KEEP_ALIVE=15m ollama serve
```

In another terminal, download the local model:

```sh
ollama pull qwen3:4b-instruct
ollama create mumble-writing -f TRIAL.Modelfile
```

Run the create command from this repository. [TRIAL.Modelfile](TRIAL.Modelfile) reuses the same weights with temperature 0, seed 42 and an 8,192-token context window; it is a sampling preset, not a fine-tuned model.

In Mumble Trial choose **Custom**, base URL `http://127.0.0.1:11434/v1`, and model `mumble-writing`. The local endpoint does not require an API key. Keep the server running while previewing. The dedicated trial server keeps its cleanup model resident for 15 minutes after its last request, then releases it. This retains roughly 3.9 GB of model/context memory during the warm period; it is not a permanently running generation job. The recognizer keeps its existing independent idle policy. This setup does not register a login service or enable cloud inference.

## Behavior and limits

### Brand dictionary

The opt-in **Brand dictionary** setting is on the Clean Dictation settings page, above English writing profiles. It applies to all final trial transcriptions, including ordinary dictation with Clean Dictation off. Its own text preview is local and does not need a cleanup provider or speech model.

The first curated list supports Blinkit, Amazon, Swiggy, Zomato, Canva, Chalk and Crayon. Known supplied variants include `Somato`, `Sumato`, `Carva` and `chokran`. Live-voice variants `blinket` and `Plinkit` require grocery-delivery context; `tomato` and `Swaggy` require an explicit food-delivery order. Tomato ingredients, soup and farm wording stay unchanged. The combined `chokran` variant means `Chalk and Crayon`, as supplied for this trial. Unlisted pronunciations are not guessed.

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

The observed sentence-start `Otter groceries/dinner from` error is corrected only before a supported delivery brand. The observed `blink me blanket` or `Plinkme blanket` phrase becomes `bring me a blanket` only directly after a Blinkit grocery order. These are bounded corrections from the voice trial, not a general phonetic or grammar system.

The dictionary starts disabled in fresh and existing settings. Turning it off restores the existing transcription behavior. Brand corrections apply to completed transcripts; this does not retrain the speech recognizer or change its live partial captions.

### English recognition and spoken email fixes

This English trial now defaults to **English** for new settings, missing language fields and a language reset. Existing explicit choices, including Auto and Hindi, are retained. For English-only dictation, select **General → Language → English**. Auto-detect can pick another language for short or accented speech; this change does not claim to repair the model's automatic language detector. The selected model must support the chosen language.

The shared batch/live recognition run plan passes English explicitly to supported engines without requesting translation. Auto is still available for intentional multilingual use. The trial's active Nemotron model supports the explicit English selection.

Enable **Formatting → Spoken email addresses** to format addresses locally. After an explicit cue such as `send an email on` or `email me on`, a split name before a written numeric account is joined: `email me on Alex smith211@example.com` becomes `email me on alexsmith211@example.com`. A whole standalone fragment such as `Alex smith211@example.com` also joins to `alexsmith211@example.com`. This exception requires a numeric account suffix and a short name, with no surrounding prose. Generic recipient wording such as `Contact Alex smith211@example.com`, display-name/angle-bracket addresses and complete written addresses stay unchanged. Spoken full-name addresses also work after these cues, including digit words such as `Alex smith two one one at example dot com` and leading zeros. Address cues accept up to 12 name/digit tokens, still subject to the existing address validation. The observed recognizer variant `at the` is also accepted before a complete dotted domain in an explicit email cue or a standalone address fragment. Standalone spoken names can include a bounded trailing sequence of digit words, preserving leading zeros. No personal address is hardcoded, and no missing domain is guessed. A wrongly recognized name is not guessed or silently replaced.

When Spoken email addresses is enabled, deterministic email formatting runs before model cleanup. Recognized addresses then use the existing exact-address preservation checks, so the model cannot acceptably move account digits into a domain or drop digits. A standalone address bypasses the model and returns only the address, without an invented display name. A failure of protected-text validation retains the prepared transcript, which can forgo grammar cleanup.

### Punctuation, grammar and visible history

The enabled profile now runs on regular dictation as well as Clean Dictation. This is an intentional trial-only change. The recording shortcut stays unchanged. Turning the profile or Clean Dictation off restores regular dictation without model cleanup.

The [sourced rule set](ENGLISH_GRAMMAR_PUNCTUATION.md) covers clause boundaries, full stops, direct and indirect questions, commas, lists, capitalization, agreement, verb forms and article choices. The compact companion [prompt](ENGLISH_PUNCTUATION_PROMPT.txt) and [formatter instructions](ENGLISH_FORMATTER_PROMPT.txt) are compiled into both profiles. The full rule documents remain the reference; duplicated explanations are omitted from the runtime prompt. These instructions do not retrain the recognizer, prove perfect grammar or recover missing words. Repeated requests are preserved unless explicitly retracted. Protected names, email addresses and ordinary-word counts are checked before accepting model output. Failures and timeouts retain the prepared transcript.

The observed `sriggy` variant becomes `Swiggy` only in the dictionary's food-order context. `Painter Tomato` becomes `paint a tomato` only when it is an art instruction on a canvas at a sentence boundary, or immediately follows a Canva/then command. Descriptions of a painter, quoted wording and addresses remain protected. Unclear uses remain unchanged.

Successful plain statements receive a final full stop if the model omitted it. Bare addresses, digit codes, quoted literals and uncertain question endings are left to their existing handling. The model is still responsible for sentence structure and question marks.

History now displays formatted text when nonblank formatted output exists, and copies the displayed text. **Show original transcript** reveals the transcript before model cleanup; **Show formatted transcript** restores the formatted view. The underlying original and recording are retained. The original transcript can already contain the local dictionary and email corrections.

The regular dictation output path can be previewed without recording or paste:

```sh
"/path/to/Mumble Trial.app/Contents/MacOS/mumble-trial" --preview-dictation "order dinner from Zomato and sriggy create a post in Canva Painter Tomato on the canvas"
```

The JSON result contains `original`, `output` and `applied`. Unlike `--preview-writing-profile`, this command also works with profiles disabled and exercises the actual regular-dictation routing. `--transcribe-file` remains an ASR/local-formatting benchmark; it does not invoke model grammar cleanup.

### Writing profiles

With Clean Dictation enabled, enabled profiles apply to regular dictation and the Clean Dictation shortcut. Turning the profile off restores the ordinary local number/email path. The selected cleanup provider also receives regular dictation while the profile is enabled, together with the saved context and examples. The local trial uses the existing loopback Ollama provider. No provider is selected or installed automatically by this change. A successful profile controls contextual numbers itself, so a final blanket conversion cannot change `two books` back to `2 books`.

Clear standalone spoken or written email addresses use the existing local email formatter and bypass the model. This keeps `alex attherate example dot com` as exactly `alex@example.com`, without an unspoken `Email` prefix. Surrounding sentences still use normal cleanup.

For model-based cleanup, missing configuration, provider errors, empty responses and timeouts preserve the exact original transcript. A small conservative check also rejects output that removes all explicit negation or changes an already-written email address. This is not a complete meaning or factual-value validator. Grammar, contextual numbers and emails within sentences depend on the chosen model; the prompt alone does not guarantee correctness. Non-English text is instructed to remain unchanged.

Writing profiles have a 30-second cleanup deadline to allow local model startup. The existing custom-prompt cleanup path retains its five-second deadline.

The profile replaces the legacy custom cleanup prompt while enabled. Turning it off restores the selected custom prompt. Context and examples are stored locally with trial settings and sent with model-based preview/cleanup requests to the provider you select. No provider credentials are supplied by this repository.

## Observed checks on 29 November 2026

### Current performance revision

- The dedicated local trial cleanup server now uses a 15-minute idle residency instead of 60 seconds, with the existing model, sampling preset and context size. It remained loaded with the same expiry after an observed 87-second idle interval. The recognizer's separate idle setting is unchanged.
- The two compiled runtime prompt files omit duplicated explanations while the full English rule documents remain the reference. With the active saved profile, model instructions decreased from 11,026 to 6,857 characters, approximately 38%. User context and examples were retained.
- The direct-model comparison covered 79 inputs: the 75 specification examples plus mixed brands/ordinary words, repeated requests, direct/indirect questions and protected email digits. The old prompt matched 62 expectations exactly; the final compact prompt matched 65. These are raw model responses, before deterministic email formatting, output validation and final punctuation; they are not native acceptance results.
- The installed app's regular-dictation output path was then checked on 84 typed inputs, including all 79 comparison inputs and five observed-variant/local-email controls. It matched 80 expectations exactly. Basic grammar and the targeted brands, ordinary words, repeats, negation, email spellings and leading zeros passed. Three differences were valid style variations: a serial comma, a long-form date and spelled-out measurement units. The remaining arithmetic-expression case still used words, an existing model limitation. This is not a claim that every possible grammar or number-format request is correct.
- In a back-to-back comparison on the same plugged-in Mac, the same paragraph took 21.8 seconds cold and 9.2–9.6 seconds warm with the old embedded prompt, versus 12.6 seconds cold and 6.4–7.4 seconds warm with the compact prompt. All six final outputs were identical. No compiler or static checks ran during this comparison. These are native cleanup/output-path wall times including process startup, not microphone-to-paste timings. They are a small sample, not a guaranteed speedup. Earlier exploratory runs varied and included cleanup timeouts.
- The real native profile preview also corrected a combined grammar/observed-brand/ordinary-canvas/spoken-email sample, retaining leading zeros and negation. After the existing trial Accessibility entry was refreshed with user Touch ID, normal settings reopened and copying a History result into the native example field preserved it exactly. This was typed-preview and clipboard acceptance, not a fresh microphone take.
- Lint, formatting, settings tests, keyboard tests, frontend/native build and code-signature checks passed. Clippy completed with warnings. The runtime text changed; the existing formatting and protected-text logic was retained. Fresh microphone/cross-app paste and Windows acceptance on this revision remain separate checks.

### Spoken-email revision

- All 319 native tests passed on the final source. New regressions cover a standalone split numeric account, standalone full names followed by digit words, leading zeros, custom domains, bounded `at the` variants, unchanged recipient/display-name prose, disabled local formatting and rejection of cleanup that drops or moves account digits.
- The preceding fresh voice test passed its brand, ordinary-word and punctuation checks but failed email formatting. One take misplaced digit words into a domain; another dropped the digits. The subsequent take recognized a first name separately from a written numeric account. These are formatting regressions, separate from an occasional misrecognized first name. Personal recordings and exact addresses remain local.

- The rebuilt and installed Apple Silicon app passed code-signature verification. Replaying both saved short email recordings through the recognizer and the regular-dictation output path returned the exact intended continuous address, preserving the numeric suffix and adding no display name. The full saved paragraph retained its brands, ordinary words, punctuation and email digits. Its previously misrecognized first name remained misrecognized, as expected; this change does not guess name spelling.
- Both short recordings were also re-transcribed in the installed native History view. Each displayed the exact intended bare address. Copying the split-account result into the native example field preserved that address exactly. The normal settings screen reopened after refreshing only the trial's stale Accessibility entry.
- Lint, formatting, frontend build and the native suite passed. Clippy completed with warnings. Fresh microphone/paste acceptance on this email revision and Windows acceptance remain pending.

### Punctuation revision

- The Apple Silicon app was rebuilt, installed and code-signature verified. All 317 native tests passed; lint, formatting, frontend build, settings and keyboard checks passed. Clippy completed with the existing warnings.
- All 56 packaged dictionary acceptance cases passed, including the new contextual `sriggy` and `Painter Tomato` cases and literal-word controls.
- The latest user-recorded paragraph was replayed through the installed Nemotron recognizer in English and the regular-dictation output path with the saved Grammar only profile. It corrected both target phrases, added sentence breaks and the comma before `then resize`, and supplied the final full stop. The email, repeated statements, brands and ordinary blanket/canvas/tomato counts passed the targeted checks. Model cleanup took approximately 15 seconds on this recorded paragraph; other input and model-startup times can vary.
- Re-transcribing that same recording in the real native History view displayed the formatted output by default. Show original/Show formatted worked, and copying each view into the native example field matched its corresponding stored text exactly. The original transcript and recording remain available. No personal audio or exact transcript is committed here.
- Grammar only, English, dictionary/email switches and the existing Fn recording shortcut remained saved. A fresh live microphone take on this revision, cancellation, cross-app paste and Windows native acceptance remain pending. The saved-recording result is not a guarantee of general English grammar or unseen accents.

### Earlier trial rounds

The following results describe earlier revisions and their then-observed limitations; the current checks above supersede their test counts and targeted punctuation results.

- Apple Silicon app build, code-signature verification, frontend build, lint, formatting, keyboard tests and settings tests passed. The native suite passed 314 tests, including observed voice variants, split numeric email accounts, full-paragraph corrections, English recognition intent, brand context, protected-word cleanup fallback, legacy Custom Words isolation, native command registration and standalone-email regressions. Clippy completed with warnings. After expanding the spoken-email cue limit, all nine formatter module tests passed against the final formatter source, including first-pass output and repeated-formatting checks.
- The packaged app opened in text-preview mode without Microphone or Accessibility prompts. Profile saving, both format selections, restart persistence, provider persistence, unsaved-preview gating, original-text fallback and blank/oversized input rejection were exercised in the real native app.
- Ten selected Grammar only cases ran through the native cleanup command with the local `mumble-writing` preset and starter context. Five matched their specification exactly; five omitted the final period. Grammar, covered number forms, OTP leading zeros, negation and email content were correct in these samples. This is **not** a passing result for the full 75-case specification.
- Three longer Work message samples corrected grammar, retained negation, used `Mumble` from context, formatted `25` and `₹20,000`, and converted a spoken email. One initial `hi` remained lowercase. Capitalization and sentence-ending punctuation still need improvement.
- Additional packaged checks returned exactly `alex@example.com` for a bare spoken address, preserved `one@example.com`, and converted `I have 2 books` to `I have two books.` The standalone address was also verified through the native preview UI after fixing an unwanted `Email` prefix from the model.
- The installed brand dictionary passed all 48 exact [brand acceptance cases](BRAND_CASES.json). Six additional native writing-profile previews through the local cleanup model retained the required brands and ordinary words. These checks cover word preservation, not all grammar or semantic accuracy.
- The native dictionary UI was exercised for enable/disable, preview invalidation, correction rules and saved-switch persistence after restart. Existing settings defaulted off before explicit enabling.
- Two generated-speech WAVs were transcribed through the same local Whisper base.en Q8 model before and after the dictionary change. The ordinary sample remained exactly `Bring me a blanket, paint on the canvas, resize the canvas, buy a blanket from Amazon.` The brand sample changed from `Order groceries from blanket and bring a blanket. Create an Instagram post in Canvas.` to `Order groceries from Blinkit and bring a blanket. Create an Instagram post in Canva.` This is generated-speech evidence, not acceptance of a real microphone or the user's accent.
- A live user microphone test exposed new ASR variants and a split email name. With English selected and the installed Nemotron model, the same two saved recordings were replayed before and after the fixes. Both final replays passed the targeted brand, bring-me phrase, email, English-script and ordinary blanket/canvas word-count checks. The initial revision still split the first name when the recognizer emitted spoken digit words; expanding the bounded address cue fixed that first-pass failure. All 48 packaged dictionary cases passed, including ordinary tomato, blanket and canvas controls. These are targeted corrections, not a full ASR or grammar pass: the longer recording still included the general recognition error `paragain` for `paragraph`, and regular dictation retained run-on punctuation. The exact personal transcripts and address remain in local evidence only.
- English selection, email formatting and brand dictionary remained enabled after app replacement/restart, and the user-selected Fn shortcut was retained. The prior Hindi output under Auto was reported by the user; no Hindi-output baseline was captured. English-only operation is verified with English selected, not by claiming the automatic detector is repaired.
- A fresh microphone take on this final build, Windows native trial builds, cancellation and cross-app paste acceptance remain pending. No trial release or upstream PR has been created.

## Implementation and acceptance

1. Inspect the current native formatting pipeline and optional Clean Dictation flow before changing behavior. Keep dictated text separate from executable instructions.
2. Add opt-in English grammar and contextual-number formatting. Preserve existing output when the trial is disabled. Preserve the original transcript if formatting fails or its meaning is uncertain.
3. Follow the priority order in ENGLISH_RULES.md. Protect email addresses, URLs, names, code, identifiers, negatives, approximate values and the speaker's certainty.
4. Use ENGLISH_CASES.json as the initial specification. Add tests that invoke the real implementation. Compare the raw transcript and formatted result; do not treat the expected examples as actual output.
5. Check normal recording, cancellation, repeated dictation, shortcut conflicts, settings persistence and paste into a normal text field. Test the real packaged app on Mac and Windows separately from browser mocks.
6. Run the repository's relevant lint, formatting, build and native checks. Record source revisions, observed results and unresolved failures.
7. Review successful examples and failures together. Create an upstream PR only after the trial is accepted. No upstream PR is part of this setup.

The prompt cannot guarantee grammar correction or preserve every possible meaning. Review the trial output before accepting it. Configure providers locally; this repository contains no API credentials, model weights or personal transcripts.
