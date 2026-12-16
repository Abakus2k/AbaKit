# How an app asks for a kit change

An app keeps no widget of its own (see [conventions.md](conventions.md)). When it needs a widget, a
prop or a fix the kit lacks, it asks; the kit session builds it generically and releases it, and
the app then moves to the new tag. This document is that process, in six steps.

## 1. Request

An app builder that needs something the kit lacks does not build it. It writes ONE journal record
into the kit's local `.claude/journal/` folder (local and ignored by git, so the app's name may
appear there) with these fields:

- `need`: what is missing, stated generically ("a list row that can be tinted ok, warn or
  danger").
- `use`: what the app will do with it.
- `proposed_api`: optional, the call the app would like to write.
- `blocking`: yes or no (does the app's release wait for it).
- `from`: the app.

A stopgap in the app is allowed only where the release cannot wait. It is marked
`KIT GAP (AbaKit vX.Y.Z): ...` (the version in which the kit is expected to have it) and removed in
the move to that version.

## 2. Generalise

The kit session (or the kit builder of a wave) turns the need into a generic API:

- names that say what the piece is, not who asked;
- an app's own look through props, slots or CSS custom properties, never through a class that
  names the app;
- invented fixtures and gallery data, never an app's data;
- both twins (aba-ui and the maud twin in aba-kit) when a server-rendered page can use it;
- a gallery page, a markup fixture both twins compare, a host test and a browser test.

New class names are searched in the apps' stylesheets before the commit: a kit class must not
collide with an app rule.

## 3. Release

- An additive API is a minor release (before 1.0: `0.N.0`); a fix is a patch release.
- The CHANGELOG has a line per change, and a `Breaking` line whenever markup or a public struct
  changes (a new public field breaks a struct literal).
- `docs/adopt-v0.N.md` says what an app does with each new API.
- The tag (`vX.Y.Z`) is cut only on a commit whose CI run (Linux and Windows jobs) is green, and a
  tag is never moved.

## 4. Bump

Each app moves in its own package: the two pins (`aba-kit` and `aba-ui`) onto the new tag, then
`cargo update -p aba-kit -p aba-ui -p aba-core` (or the owner's bump script), its own checks and its own
promote. A patch release may flow by that script once its CI is green.

## 5. Public checklist before every kit commit

The kit repo is public. Before each commit grep the staged diff and the commit message for:

- a local path (`[A-Za-z]:[\\/]`);
- the names of private repos, hosts and people (the list is in the kit's local
  `.claude/CONTEXT.md`, never in a public file);
- an app's name and app data.

Fixtures are invented, there is no screenshot of an app, and a commit message describes the
widget, not the app that asked for it.

## 6. In a wave

When several packages run together, the plan puts the kit packages first and each app package names
the kit API it uses. An app builder that finds that API short writes the journal record of step 1
and stops that piece; it does not build the widget in the app.
