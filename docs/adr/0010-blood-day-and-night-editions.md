# ADR 0010: The Blood app has day and night editions

## Context

[ADR 0005](0005-tailwind-token-architecture.md) made the app dark-only, because no
theme toggle existed and the light theme was never seen. The Blood app adopts the
[Koguchi design](../design/README.md), which is drawn as a printed page in two
editions.

## Decision

The Blood app follows the system setting: a day edition and a night edition. There
is no toggle and nothing is stored. This replaces the dark-only rule of ADR 0005
for the Blood app only. The legacy web app keeps that rule.

The stylesheet writes day values first and night values under
`@media (prefers-color-scheme: dark)`. It does not use `light-dark()`, so a
browser without it gets the same colours.

## Consequences

- Every colour pair has to be checked twice, for contrast and for meaning that
  does not rest on colour alone.
- Forced colours replace both editions, so state is also carried by text, borders
  and patterns.

## Status

Accepted (2026-12-30)
