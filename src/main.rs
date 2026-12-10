#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::WebviewUrl;

fn is_allowed_host(host: &str) -> bool {
    host == "reddit.com"
        || host.ends_with(".reddit.com")
        || host == "redd.it"
        || host.ends_with(".redd.it")
        || host == "redditmedia.com"
        || host.ends_with(".redditmedia.com")
        || host == "redditstatic.com"
        || host.ends_with(".redditstatic.com")
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url = "https://www.reddit.com/"
                .parse::<tauri::Url>()
                .expect("invalid Reddit URL");
            let privacy_script = r#"
(() => {
  const removePromoted = () => {
    document.querySelectorAll(
      'shreddit-ad-post, [data-adclicklocation], [data-testid="promoted-post"], [slot="ad"]'
    ).forEach(el => el.remove());
  };
  removePromoted();
  if (document.documentElement) {
    new MutationObserver(removePromoted).observe(document.documentElement, {
      childList: true,
      subtree: true
    });
  }
})();
"#;
            let _window = tauri::WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("RedClean")
                .inner_size(1280.0, 800.0)
                .min_inner_size(800.0, 500.0)
                .resizable(true)
                .decorations(true)
                .visible(true)
                .initialization_script(privacy_script)
                .on_navigation(|url| {
                    url.scheme() == "https"
                        && url.host_str().map(is_allowed_host).unwrap_or(false)
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running RedClean");
}
