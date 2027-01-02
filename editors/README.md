# Editor support for ond

Three editors, one vocabulary. Everything here is generated from, or checked
against, the compiler in `crates/ondine-lang/`; a word that the checker accepts
should colour, and a word it rejects should not.

| Directory | What it is |
| --- | --- |
| `tree-sitter-ond/` | the grammar: `grammar.js`, the generated parser, the highlight and fold queries, the corpus tests |
| `vscode/` | the VS Code extension: TextMate grammar, language configuration, `package.json` |
| `zed/` | the Zed extension: `extension.toml` pinned to this repository, and its copy of the queries |

The TextMate grammar is also what `site/` feeds to Shiki, so the documentation
site and the editor colour the same file the same way.

## Installing

**VS Code** (or Cursor, VSCodium, any fork):

```sh
cd editors/vscode
npx @vscode/vsce package          # writes ond-0.1.0.vsix
code --install-extension ond-0.1.0.vsix
```

**Zed**, as a dev extension: `zed: extensions` → *Install Dev Extension* →
pick `editors/zed`. Zed clones this repository at the revision in
`extension.toml`, compiles `editors/tree-sitter-ond/src/parser.c` and loads
`editors/zed/languages/ond/highlights.scm`. Nothing else is needed; the
extension has no Rust code beyond the required stub.

`extension.toml` pins a commit, so a grammar change needs `rev` bumped to a
commit that contains it — otherwise Zed keeps building the old parser.

**Neovim** 0.9+, with `nvim-treesitter`:

```lua
vim.treesitter.language.register('ond', 'ond')
-- after adding editors/tree-sitter-ond to the runtime path:
require('nvim-treesitter.parsers').ond = {
  install_info = { url = '<path to editors/tree-sitter-ond>', files = { 'src/parser.c' } },
}
```

**Helix** and anything else that reads tree-sitter grammars: point it at
`editors/tree-sitter-ond`; `tree-sitter.json` carries the scope (`source.ond`),
the file type (`ond`) and the query paths.

Neither extension is published yet, and neither can be as things stand: the VS
Code Marketplace needs a publisher token, and the Zed registry wants each
extension in its own repository, so `editors/zed` would have to become a
sibling of this one first. Both install from this checkout today, which is what
matters while the language still moves.

## What colours

The same split in all three editors:

| Construct | Scope (TextMate) | Capture (tree-sitter) |
| --- | --- | --- |
| `scene`, `as`, `let`, `on`, `every`, `follows` | `keyword.control.ond` | `@keyword` |
| `background`, `palette`, `center`, `finish`, `mirror`, `tile`, `kaleidoscope`, `polar` | `keyword.other.setting.ond` | `@keyword` |
| `strands`, `filaments`, `stars`, … `surface` | `entity.name.type.layer.ond` | `@type` |
| `pulse`, `tighten`, `glow`, `tint`, `lean`, `hold`, `release` | `support.function.action.ond` | `@function.builtin` |
| `noise`, `random`, `clamp`, `lerp`, `smoothstep`, `vec2` | `support.function.builtin.ond` | `@function.builtin` |
| `cpu.load`, `weather.rain`, … (the 42 signals) | `variable.other.signal.ond` | `@variable.other.member` |
| `out_cubic`, `in_sine`, … | `support.constant.easing.ond` | `@constant.builtin` |
| `pi`, `round` | `constant.language.ond` | `@variable.special` |
| `i`, the index inside a family | `variable.language.index.ond` | `@variable.special` |
| `palette[…]` | `support.function.builtin.ond` | `@variable` |
| `#7fe3ff` | `constant.other.color.ond` | `@constant.other.color` |
| `3s`, `250ms` | `constant.numeric.duration.ond` | `@number` |
| `radius:` | `support.type.property-name.ond` | `@property` |

A parameter name is a word followed by `:`; a signal is a source word followed
by `.` and a field. Nothing else in the language needs a rule, which is why the
grammar is short.

## Working on the grammar

```sh
cd editors/tree-sitter-ond
tree-sitter generate        # rewrites src/parser.c from grammar.js
tree-sitter test            # the corpus in test/corpus/core.txt
tree-sitter parse ../../scenes/*.ond
```

`src/parser.c`, `src/grammar.json`, `src/node-types.json` and `src/tree_sitter/`
are committed: Zed and Neovim compile the C directly and never run Node.

The corpus is written from the language as the checker defines it, not from the
grammar as it happens to behave. Three rules that look like mistakes but are
not:

* `let` may appear inside the scene block and after it, never before it — the
  compiler expects `scene` first.
* `center` takes two plain numbers, so `center: (-0.1, 0.5)` does not parse;
  negative offsets belong in a layer parameter.
* `every 45s { … }` takes a duration or a bare number, and an optional
  `> 0.5` condition.

After changing `grammar.js`, run `tree-sitter generate`, then
`tree-sitter test`, then parse every scene:

```sh
for f in ../../scenes/*.ond; do tree-sitter parse --quiet "$f" || echo "FAIL $f"; done
```

All 85 shipped scenes parse with no `ERROR` node; that is the bar for a change.

### The two query files

`tree-sitter-ond/queries/highlights.scm` is the source of truth. Zed needs its
own copy at `zed/languages/ond/highlights.scm`, and the two must stay identical:

```sh
diff editors/tree-sitter-ond/queries/highlights.scm editors/zed/languages/ond/highlights.scm
```

`folds.scm` folds every brace block, `indents.scm` indents between them.

## Changing the language

Adding a layer, an action or an easing means touching four places:

1. the compiler, in `crates/ondine-lang/src/` — this is what decides;
2. `editors/tree-sitter-ond/grammar.js` — layer names live in `LAYER_KINDS`;
3. `editors/tree-sitter-ond/queries/highlights.scm` — actions and easings are
   `#any-of?` lists;
4. `editors/vscode/syntaxes/ond.tmLanguage.json` — the same words as regular
   expressions.

Then regenerate the parser and rebuild the site, which reads that TextMate file:

```sh
cd site && npm run build
```
