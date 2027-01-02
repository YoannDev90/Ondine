; Highlights for ond, the scene language of Ondine.
;
; Capture names are the ones both tree-sitter CLI, Neovim and Zed understand:
; Zed resolves `@constant.other.color` through `@constant`, Neovim through
; `@constant.other.color`, so nothing here falls through to plain text.

; --- comments and strings -------------------------------------------------

(comment) @comment

(string) @string
(escape_sequence) @string.escape
(scene_declaration name: (string) @string.special)

; --- structure ------------------------------------------------------------

[
  "scene"
  "as"
  "let"
  "on"
  "every"
  "finish"
  "background"
  "palette"
  "follows"
  "center"
  "mirror"
  "tile"
  "kaleidoscope"
  "polar"
] @keyword

(layer_kind) @type

[
  "{"
  "}"
  "("
  ")"
  "["
  "]"
] @punctuation.bracket

[
  ","
  "."
  ":"
  "="
] @punctuation.delimiter

; --- the scene body -------------------------------------------------------

(param name: (identifier) @property)
(finish_term name: (identifier) @property)
(named_argument name: (identifier) @property)
(modifier axes: (identifier) @property)

(family alias: (identifier) @variable.parameter)
(layer alias: (identifier) @variable.parameter)
(let_binding name: (name) @variable)
(action target: (identifier) @variable)

; --- rules ----------------------------------------------------------------

(on_rule signal: (name) @variable.other.member)
(every_rule period: (duration) @number)
(comparison_operator) @operator

(action name: (identifier) @function)
((action name: (identifier) @function.builtin)
 (#any-of? @function.builtin
   "pulse" "tighten" "glow" "tint" "lean" "hold" "release"))

; --- expressions ----------------------------------------------------------

(number) @number
(color) @constant.other.color
(duration) @number

(binary_expression operator: _ @operator)
(unary_expression operator: "-" @operator)

(call_expression function: (identifier) @function.call)
((call_expression function: (identifier) @function.builtin)
 (#any-of? @function.builtin "noise" "random" "clamp" "lerp" "smoothstep" "vec2"))

(name) @variable
((name) @variable.special
 (#any-of? @variable.special "i" "pi" "round"))

; easings and the finish keywords are words, not calls: `ease: out_cubic`
((name) @constant.builtin
 (#any-of? @constant.builtin
   "linear"
   "in_quad" "out_quad" "in_out_quad"
   "in_cubic" "out_cubic" "in_out_cubic"
   "in_sine" "out_sine" "in_out_sine"
   "in_back" "out_back"))
