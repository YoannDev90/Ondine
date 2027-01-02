/**
 * Tree-sitter grammar for ond, the scene language of Ondine.
 *
 * The grammar follows `crates/ondine-lang/src/{lexer,parser}.rs` token for
 * token, but it is deliberately more forgiving than the compiler: a half-typed
 * scene still has to highlight in an editor, and the checker is what judges a
 * file. Node names match the parser's own vocabulary (`param`, `action`,
 * `rule`), so the highlight queries read like `docs/language.md`.
 */

const LAYER_KINDS = [
  'filaments',
  'stars',
  'ripple',
  'caustic',
  'smoke',
  'crystal',
  'ocean',
  'aurora',
  'moon',
  'precip',
  'ridge',
  'bolt',
  'frond',
  'surface',
];

const binary = ($, precedence, operator) => prec.left(precedence, seq(
  field('left', $._expression),
  field('operator', operator),
  field('right', $._expression),
));

module.exports = grammar({
  name: 'ond',

  extras: $ => [/\s/, $.comment],

  word: $ => $.identifier,

  rules: {
    source_file: $ => seq(
      $.scene_declaration,
      repeat($._statement),
    ),

    comment: $ => token(seq('//', /.*/)),

    scene_declaration: $ => seq(
      'scene',
      field('name', $.string),
      field('body', $.block),
    ),

    block: $ => seq(
      '{',
      repeat($._scene_item),
      '}',
    ),

    _scene_item: $ => choice(
      $.background_setting,
      $.palette_setting,
      $.center_setting,
      $.family,
      $.layer,
      $.finish_block,
      $.let_binding,
      $.modifier,
    ),

    background_setting: $ => seq(
      'background',
      ':',
      field('value', $.color),
    ),

    palette_setting: $ => seq(
      'palette',
      ':',
      '[',
      optional(seq($.color, repeat(seq(',', $.color)), optional(','))),
      ']',
      optional(seq('follows', field('follows', $._expression))),
    ),

    center_setting: $ => seq(
      'center',
      ':',
      '(',
      field('x', $.number),
      ',',
      field('y', $.number),
      ')',
    ),

    family: $ => seq(
      'strands',
      field('count', $.number),
      'as',
      field('alias', $.identifier),
      field('body', $.param_block),
    ),

    layer: $ => seq(
      field('kind', $.layer_kind),
      'as',
      field('alias', $.identifier),
      field('body', $.param_block),
    ),

    layer_kind: $ => choice(...LAYER_KINDS),

    param_block: $ => seq(
      '{',
      repeat(choice($.param, ',')),
      '}',
    ),

    param: $ => seq(
      field('name', $.identifier),
      ':',
      field('value', $._expression),
    ),

    finish_block: $ => seq(
      'finish',
      '{',
      repeat(choice($.finish_term, ',')),
      '}',
    ),

    finish_term: $ => seq(
      field('name', $.identifier),
      ':',
      field('value', $._expression),
    ),

    modifier: $ => choice(
      seq('mirror', ':', field('axes', $.identifier)),
      seq('tile', ':', field('count', $.number)),
      seq('kaleidoscope', ':', field('count', $.number)),
      'polar',
    ),

    _statement: $ => choice($.rule, $.let_binding),

    let_binding: $ => seq(
      'let',
      field('name', $.name),
      '=',
      field('value', $._expression),
      optional(','),
    ),

    rule: $ => choice($.on_rule, $.every_rule),

    on_rule: $ => seq(
      'on',
      field('signal', $.name),
      optional(field('condition', $.condition)),
      field('body', $.action_block),
    ),

    every_rule: $ => seq(
      'every',
      field('period', choice($.duration, $.number)),
      optional(field('condition', $.condition)),
      field('body', $.action_block),
    ),

    condition: $ => seq(
      field('operator', $.comparison_operator),
      field('value', $._expression),
    ),

    comparison_operator: $ => choice('>', '<'),

    action_block: $ => seq(
      '{',
      repeat(choice($.action, ',')),
      '}',
    ),

    action: $ => seq(
      field('target', $.identifier),
      '.',
      field('name', $.identifier),
      '(',
      optional(seq($._argument, repeat(seq(',', $._argument)), optional(','))),
      ')',
    ),

    _argument: $ => choice($.named_argument, $._expression),

    named_argument: $ => seq(
      field('name', $.identifier),
      ':',
      field('value', $._expression),
    ),

    _expression: $ => choice(
      $.number,
      $.duration,
      $.color,
      $.string,
      $.name,
      $.unary_expression,
      $.binary_expression,
      $.call_expression,
      $.index_expression,
      $.parenthesized_expression,
      $.vector,
    ),

    unary_expression: $ => prec(4, seq(
      field('operator', '-'),
      field('operand', $._expression),
    )),

    // `*` and `/` bind tighter than `+` and `-`; both pairs are left associative.
    binary_expression: $ => choice(
      ...['*', '/'].map(op => binary($, 3, op)),
      ...['+', '-'].map(op => binary($, 2, op)),
    ),

    call_expression: $ => prec(5, seq(
      field('function', $.identifier),
      '(',
      optional(seq($._expression, repeat(seq(',', $._expression)), optional(','))),
      ')',
    )),

    index_expression: $ => prec.left(6, seq(
      field('value', $._expression),
      '[',
      field('index', $._expression),
      ']',
    )),

    parenthesized_expression: $ => seq(
      '(',
      field('value', $._expression),
      ')',
    ),

    vector: $ => seq(
      '(',
      field('x', $._expression),
      ',',
      field('y', $._expression),
      ')',
    ),

    // A bare word, or a signal read through its source: `heat`, `cpu.load`.
    name: $ => prec(7, seq(
      field('first', $.identifier),
      repeat(seq('.', field('rest', $.identifier))),
    )),

    identifier: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    number: $ => token(/[0-9]+(\.[0-9]+)?/),

    duration: $ => token(seq(/[0-9]+(\.[0-9]+)?/, /(ms|s|m|h)/)),

    color: $ => token(/#[0-9a-fA-F]+/),

    string: $ => seq(
      '"',
      repeat(choice(
        token.immediate(/[^"\\\n]+/),
        $.escape_sequence,
      )),
      '"',
    ),

    escape_sequence: $ => token.immediate(seq('\\', /[^ \t\n]/)),
  },
});
