# Centaur Animator documentation

This documentation is written for people who will use, modify, or redistribute the application. Every claim here comes from the code in this repository: limits, field names and tool names can all be found in `src/`.

## Suggested reading order

| If you want to… | Read |
|---|---|
| open the app for the first time | [03-gui-guide.md](03-gui-guide.md) |
| build from source | [02-build.md](02-build.md) |
| change the render engine or rig | [01-architecture.md](01-architecture.md), [04-rig-and-pose.md](04-rig-and-pose.md) |
| change animation or keyframes | [05-animation.md](05-animation.md) |
| use the AI assistant | [08-ai-assistant.md](08-ai-assistant.md) |
| render video without a GUI | [11-cli.md](11-cli.md) |
| understand the project file | [13-project-format.md](13-project-format.md) |
| fix something that broke | [14-troubleshooting.md](14-troubleshooting.md) |
| contribute | [15-contributing.md](15-contributing.md) |

## Document list

| # | File | Scope |
|---|---|---|
| 00 | `00-index.md` | Documentation map (this file) |
| 01 | `01-architecture.md` | Layers, modules, data flow, dependency rules |
| 02 | `02-build.md` | Prerequisites, native build, cross build, vendored codecs |
| 03 | `03-gui-guide.md` | Layout, panels, shortcuts, workflow |
| 04 | `04-rig-and-pose.md` | Skeleton, bone roles, limits, posing, picking |
| 05 | `05-animation.md` | Keyframes, interpolation, flipbook, translation, sampler |
| 06 | `06-avatar-maker.md` | Part IDs, part library, outfits, validation |
| 07 | `07-property-maker.md` | Property layers, images, attachment |
| 08 | `08-ai-assistant.md` | Tools, catalogue, context, skills, settings |
| 09 | `09-audio-and-dub.md` | Edge TTS, lipsync, LUFS, multi-track, preview |
| 10 | `10-export.md` | Export worker, encoder, mux, stills, geometry |
| 11 | `11-cli.md` | `CAH` flags, script format, harness binaries |
| 12 | `12-testing.md` | Suites, adding tests, visual proof |
| 13 | `13-project-format.md` | Project schema, presets, caches, chat memory |
| 14 | `14-troubleshooting.md` | Symptoms, causes, actions |
| 15 | `15-contributing.md` | Code style, commits, review, the no-comments rule |
| 16 | `16-changelog.md` | Traceable version history |

## Writing conventions

- Technical identifiers stay exactly as they appear in the code: `BoneRole::ThighL`, `Key2`, `Progress::Muxing`, `fit_attachment`. Do not translate them; they must stay searchable.
- Numbers such as 512 layers, 64 MiB per project, or 12 agent rounds are the values the code actually enforces, not suggestions.
- Where documentation and code disagree, the code wins. Fix the document in a pull request.
- User-facing identifiers inside the app (part IDs, preset folders, script fields) keep their original spelling so screenshots and file paths match.

## Screenshots

Images used by the README and by individual documents live in [`preview/`](preview/). That folder has its own [README](preview/README.md) describing the naming scheme and recommended dimensions.
