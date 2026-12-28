---
paths:
  - "src/**"
---

# Interface rules

- State and actions live in `lib/app.svelte.ts`. Components call them; they do not call Rust
  on their own.
- Every visible text goes through `t()` and exists in English and Spanish. Use Latin American
  Spanish.
- Colors come from the variables in `app.css`. The only loose colors are the flags. Gold is for the
  main action and focus, red only for errors and danger. Gold text uses `--accent-ink`.
- If something is missing, show the button that fixes it: Connect, Allow, Quit Brave, Choose.
- Check both themes, both languages and the smallest window (860 × 600).
- Icon-only buttons need `aria-label` and `title`.
- A new call to Rust also needs its fictional answer in `lib/demo.ts`.
