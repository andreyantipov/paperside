---
name: ui-components
description: How a component of the iPhone app is built from ui-sdk, Panda CSS and Solid 2. Use before adding or changing anything in src/packages/libs/ui, or a sheet, an alert, a menu, a form or state in src/packages/apps.
---

# Components of Paperside

1. Read `docs/components/<name>.md` of ui-sdk (the path is in `CLAUDE.md`) for the component that you need. Look for its
   controller, its `payload`, its states and its reasons before writing any state of your own.
2. If ui-sdk has the behaviour, use it. If it does not, follow its own skill for a new primitive.
3. Check with `pnpm run lint`, look at it with `pnpm run ui`, then in the app that the firmware serves.

## Three files, one thing each

| File                | Holds                                                                               |
| ------------------- | ----------------------------------------------------------------------------------- |
| `Name.primitive.ts` | What it takes from ui-sdk, under short names: `Root`, `Content`, `createController` |
| `Name.style.ts`     | An `sva` that names tokens and utilities of the theme                               |
| `Name.tsx`          | Puts the two together. No behaviour that ui-sdk has                                 |

## State

- A sheet, an alert and a menu know whether they are open. Create a controller (`createSheet`, `createAlert`), pass it, and
  call `open({ payload })`. What it was opened for is the payload, not a signal beside it.
- Work that a button of an alert starts is the `action` of its `Close` part: it waits, blocks and keeps the error.
- A signal is for what only the app knows: the value of a setting, the text of a search.

## Solid 2

- `props` are read where they are used, never taken apart in the parameters.
- `onSettled` with a returned cleanup sets something up once. `createMemo` with a promise loads data; `Loading` and `Errored`
  stand around what reads it.
- A write is seen after the next flush, not on the next line.

## Theme

- `theme/ios` is the only folder that knows how iOS looks, one file for each kind of value. It holds data only, helpers
  are in `theme/format.ts`. Another look is another folder like it, and no `.style.ts` changes.
- A value that is missing gets a name there. Names say what it is for (`clock`, `menuAway`), not how large it is.
- `libs/tokens/tokens.json` holds only what the screens of the reader use as well.
