# Paperside

Firmware for BOOX Picco with a web app for the phone, as an overlay on CrossPoint Reader. `README.md` has the commands and the folders.
Everything in the repository is in English.

## Read before you write

These libraries are newer than what you remember. Each one ships the documentation of the installed version. Read the
part that you need before using an API, and do not build what a library already does.

| Library                             | Where                                                                                                    |
| ----------------------------------- | -------------------------------------------------------------------------------------------------------- |
| ui-sdk: behaviour of components     | `src/packages/libs/ui/node_modules/@ui-sdk/solid/docs/llms.txt`, one file per component in `components/` |
| ui-sdk: a component that it lacks   | `src/packages/libs/ui/node_modules/@ui-sdk/core/skills/ui-sdk/SKILL.md`                                  |
| Solid 2: not React, and not Solid 1 | `src/packages/libs/ui/node_modules/solid-js/CHEATSHEET.md`                                               |
| Effect 4                            | `node_modules/effect/AGENTS.md`                                                                          |
| Panda CSS                           | https://panda-css.com/llms.txt                                                                           |
| CrossPoint and the FreeInk SDK      | `.cache/firmware`, after `pnpm run build`                                                                |

## Where code goes

- `src/packages/apps` put things together, `src/packages/libs` know no app. A library is imported by its name.
- Logic is in Rust. `src/cargo/os/bridge` is C++ only where the firmware can be reached no other way: thin services, with
  the folders and names of CrossPoint. `unsafe` is only in `src/cargo/os/src/device`.
- The reader has four layers, and each one knows only those below it: CrossPoint, hidden behind `src/cargo/os` and `Canvas`; the system,
  which is `launcher`, `runtime`, `link` and `webserver`; the SDK, which is `ui` and `sdk`; and the apps. No new screen is made with
  CrossPoint's activities.
- An app of the reader is a crate in `src/cargo/apps`, made of `src/cargo/ui`, with `app.json` and `icon.txt` as any app of
  a registry has. It asks for its menu with `Window.menu`, and the system draws that.
- What the finger means is one table for all screens, `src/cargo/ui/src/gesture.rs`. A screen only says what it is.
- What differs between the reader and a computer is behind a trait, so everything else is tested on a computer.
- Tools are TypeScript with Effect in `tools`. No shell scripts.

## TypeScript

- `type`, not `interface`. An alias from `tsconfig.json`, not `../`. A component is in `Button.tsx`, not `button.tsx`.
- Before a component of the ui library: the skills `ui-components` and `ui-grid`.

## Check

`pnpm run fix` formats, `pnpm run lint` checks, `pnpm run check` does everything and boots the firmware. The architecture is
in `.linter`: one rule per file with its reason, and its cases in `tests` under the same name. When a review finds a
mistake that a rule could have caught, add the rule. Test the app on the Home Screen of an iPhone
simulator, with the firmware in the emulator.
