# redclean

reddit in a small window. windows only.

## run (this)

```powershell
cargo build --release
```

this builds the app. the exe is at `target\release\redclean.exe`.
you need rust and the c++ build tools. webview2 comes with windows 10 and 11.

## what it does

- opens reddit.com in a native window
- keeps navigation on reddit's own sites
- hides promoted posts with a small local script

## privacy

no tracking of my own. reddit still collects data as usual.
unofficial app, not connected to reddit.

## license

mit, copyright (c) 2026 aka-captain
