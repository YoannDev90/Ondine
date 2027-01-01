# ond for VS Code

Syntax highlighting for **ond**, the scene language of
[Ondine](https://github.com/YoannDev90/Ondine): a reactive wallpaper engine for
KDE Plasma 6.

```ond
scene "tide" {
  background: #04121a
  palette: [ #04121a, #7fe3ff, #e9fbff ]
  center: (0.5, 0.5)

  caustic as c { scale: 2.4  color: palette[0.6] }
  ripple  as r { count: 4    color: palette[1] }

  finish { bloom: 0.35  vignette: 0.4 }
}

on audio.bass > 0.55 { r.pulse(0.6, over: 2s, ease: out_cubic) }
every 45s { c.glow(0.1, over: 6s) }
```

Everything the compiler knows gets its own colour: the fourteen layer kinds,
the seven actions, the easings, the 42 signals, the colours and the durations.
Brackets, comments and indentation follow the editor's settings.

## Install

```sh
npx @vscode/vsce package
code --install-extension ond-0.1.0.vsix
```

Files ending in `.ond` open with this grammar automatically.

## Elsewhere

The same vocabulary colours in Zed (via the tree-sitter grammar in
`editors/tree-sitter-ond`), in Neovim and in Helix. `editors/README.md` in the
repository lists the scope of every construct.
