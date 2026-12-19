# RedClean

<img src=".github/assets/redclean-preview.png" alt="RedClean application preview" width="960">

Reddit as a desktop window, without the browser around it.

A Tauri shell around reddit.com: the system webview does the work, navigation is restricted to Reddit's domains, and a small script hides promoted posts. It is meant to be boring and light, nothing more.

Windows, with WebView2.

## Build

```powershell
cargo build --release
```

The binary is `target\release\redclean.exe`.

## Privacy

No tracking of my own. Reddit collects what it collects, according to its policies and your account settings.

Reddit is a trademark of its owner. Unofficial client, no affiliation.

## License

MIT, copyright (c) 2026 AKA-CAPTAIN. See [LICENSE](LICENSE).
