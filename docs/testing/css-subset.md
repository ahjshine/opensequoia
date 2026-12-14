# CSS subset (static documents)

Status: implemented and tested increment; **not** CSS conformance and not a compatibility claim.
Owner: root integration. Source: `crates/engine/src/css.rs` + styled flow in `crates/engine/src/layout.rs`.

## Supported surface

- The engine reads `<style>` elements and inline `style` attributes. It does not fetch external stylesheets.
  CSS comments become spaces to keep adjacent tokens separate. Supported keywords ignore ASCII case.
- Selectors include `*`, types, `.class`, `#id`, `type.class`, `type#id`, `*.class`, `*#id` and comma-separated
  lists. A list applies once at the highest matching specificity. Combinators, namespace, attribute and
  pseudo selectors remain unsupported.
- In this author cascade, a trailing `!important` outranks all normal declarations, including inline styles.
  Within each importance level, inline styles have specificity 1000. An ID adds 100, a class adds 10,
  a type adds 1 and `*` adds 0. Later declarations win ties. Each supported shorthand component competes
  separately. Children inherit text values without inheriting their priority.
- Supported declarations
  - `color`, `background-color`, `background` and border colours accept `#rgb`, `#rrggbb`, opaque `rgb()`
    and 16 names (aqua, black, blue, fuchsia, gray, green, lime, maroon, navy, olive, purple, red, silver,
    teal, white, yellow). The `background` shorthand accepts a single colour or `none` to clear an earlier
    fill. Images, gradients and multiple layers remain unsupported.
  - `rgb()` accepts three unsigned integer channels in the range 0–255 or 0–100%. Percentages round to
    the nearest byte, with halves rounding up. Space-separated syntax can mix units, as in
    `rgb(100% 128 0)`. Comma-separated syntax requires one unit throughout, as in `rgb(255, 128, 0)`.
    Alpha, fractions, signs, out-of-range values and nested functions reject the whole declaration.
  - `font-size`: integer px, 1-256 (the IPC v2 display bound; larger values are unsupported).
  - `font-weight`: `normal` or `bold`; `text-align`: `left`, `center`, `right`.
  - `margin`/`padding` (+ `-top/right/bottom/left`): 1-4 integer px values, shorthand expansion.
  - `border`, `border-width`, `border-style` (`solid`/`none`), `border-color`: width affects layout and a solid border is painted as four axis-aligned fill records after its content. `border` accepts up to three width/style/colour tokens in any order; a width-only `border: Npx` still means a solid width of N (a documented subset deviation, since CSS would default the omitted style to `none`); `border:none` resets both width and style. Dashed/dotted/double tokens reject the whole declaration and are counted unsupported. Unlike full CSS shorthand reset semantics, omitted components are not reset; only the tokens present are applied (for example, `border: red` after `border: 2px solid blue` keeps the earlier width and style).
  - `display`: `block`, `inline`, `none`. `none` suppresses the subtree.
- Inheritance: text colour, size, weight and alignment inherit; background colour and box properties do not.
- Defaults: `html`/`body` and `p`/`div`/headings are block boxes; body is 16px and colour `#1c2923`; headings are bold with absolute default sizes (32/28/24/20/18/16px, not em-relative); `<b>`/`<strong>` bold.

## Layout behaviour

Normal flow only: block/inline boxes, word wrap, text alignment within the content box, and
margin/padding/border insets. An explicit `background-color` on a block box becomes an IPC v2 fill
record covering its content, padding and border box, painted before its descendants; it does not
propagate from `body` to the canvas, and inline backgrounds are not painted. A solid block border
becomes four fill records (top, bottom, left, right) painted after the block text; corners and short
edges can overlap, and only axis-aligned solid borders are represented. There is no float, flex,
grid, positioning, collapsing margins, or bidirectional/complex shaping.

## Bounds and failure policy

- All `<style>` elements share limits of 4096 rules and 4096 parsed selectors. If a comma-separated list
  has more entries than the remaining selector budget, the engine skips that whole rule and counts it
  once before allocating selectors. Smaller rules can still use the remaining budget. A selector longer
  than 256 bytes is skipped and counted individually. Once either budget is exhausted, the engine
  counts each additional rule in the same sheet and each subsequent sheet once.
- Lengths above 100,000px, non-px units, negative values, malformed shorthands and unknown
  properties/values are skipped and counted, never fatal.
- `unsupported_css_declarations()` and `Diagnostic::UnsupportedCss` expose the count; the app's
  `--inspect` summary prints at least one diagnostic for a nonzero count.
- Layout remains bounded by `MAX_HEIGHT`, `MAX_RUNS` and the existing node cap.

## Verification

- `crates/engine/tests/css_subset.rs`: 23 tests covering specificity, source order, lists, unsupported
  accounting, supported-set accounting, font/size/weight/colour/alignment, spacing, borders, display,
  inheritance, unstyled default drift, the 1-256 IPC font bound, the shared rule budget, value case/comments,
  `border:none`, block fill geometry, border edge order/geometry, the 1-3 token border shorthand, single-colour/`none` background shorthand, and empty-block
  fill suppression; a unit test covers border colour defaulting to the element's own colour.
- S04c adds 14 document-to-display regressions in `crates/engine/tests/css_extended.rs`. They check RGB
  text, fills and borders, malformed or oversized channels, comment boundaries, selector lists and their shared budget,
  per-property priority, inheritance, subtree suppression and clearing earlier fills. Reproduce with
  `cargo test --locked -p opensequoia-engine --test css_extended`.
- `crates/app/src/worker.rs` tests: a 256px styled document and block background/border fills survive
  `Document::parse` -> layout -> IPC encode/decode through the real worker boundary.
- `fixtures/background.html` is a native-paint fixture: the S04b build of `--inspect` reported no
  unsupported CSS and `--smoke-test fixtures/background.html` exercised the GDI background and block
  border fill paths before automatic close. This proves the fill calls succeed, not pixel equality or
  full CSS rendering.
- The historical S04b workspace run passed 99 tests. Its tree-construction run passed 3515 cases
  with four unsupported and no harness errors. These counts predate S04c.

## Non-claims

No CSS conformance, browser compatibility, external CSS, custom properties, `calc`, relative lengths,
selector combinators, pseudo-classes, media queries, animations/transitions, inline backgrounds, canvas
background propagation, border-radius/dashed/dotted/double styles, collapsed borders, or fonts/shaping.
Solid block borders are represented only as four fill records; this is not border-style or painted-fidelity
conformance. Values outside the subset are visible as counted unsupported declarations.
