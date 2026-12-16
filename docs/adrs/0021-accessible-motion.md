# ADR-0021: Treat motion and keyboard access as product behavior
Status: Accepted

## Context
Bid review is time-sensitive and must work for keyboard and reduced-motion users on desktop and mobile.
## Alternatives
Pointer-first canvas; static graph; keyboard controls plus reduced-motion behavior.
## Decision
Keep all actions native buttons, expose chart alternative text, preserve visible focus, and disable transitions under reduced-motion preference.
## Tradeoffs and consequences
The canvas itself is exploratory rather than fully keyboard-navigable; the ordered review list is the semantic equivalent.
## Validation evidence
Browser journeys exercise tab focus, mobile width, and reduced-motion media behavior.

