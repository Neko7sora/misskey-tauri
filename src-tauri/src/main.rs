#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::LazyLock;
use tauri::{
    menu::{Menu, MenuItem, Submenu},
    webview::NewWindowResponse,
    Manager, WebviewUrl, WebviewWindowBuilder,
};
use url::Url;

const APP_TITLE: &str = "misskey-tauri";
const RELOAD: &str = "misskey-reload";
const HOME: &str = "misskey-home";
static MISSKEY_URL: LazyLock<Url> =
    LazyLock::new(|| Url::parse("https://misskey.io").expect("valid Misskey home URL"));

#[derive(Debug, PartialEq, Eq)]
enum Destination {
    Webview,
    Browser,
    Blocked,
}

fn destination(url: &Url) -> Destination {
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        Destination::Blocked
    } else if url.origin() == MISSKEY_URL.origin() {
        Destination::Webview
    } else {
        Destination::Browser
    }
}

fn allow_navigation(url: &Url) -> bool {
    match destination(url) {
        Destination::Webview => true,
        Destination::Blocked => false,
        Destination::Browser => {
            if let Err(error) = open::that(url.as_str()) {
                // Links can contain private paths, query parameters and fragments.
                eprintln!("failed to open external link: {}", error.kind());
            }
            false
        }
    }
}

fn main() {
    tauri::Builder::default()
        .menu(|app| {
            let reload = MenuItem::with_id(app, RELOAD, "再読み込み", true, Some("CmdOrCtrl+R"))?;
            let home = MenuItem::with_id(app, HOME, "ホームを開く", true, None::<&str>)?;
            let navigation = Submenu::with_items(app, "Misskey", true, &[&reload, &home])?;
            #[cfg(target_os = "macos")]
            let menu = Menu::default(app)?;
            #[cfg(not(target_os = "macos"))]
            let menu = Menu::new(app)?;
            menu.append(&navigation)?;
            Ok(menu)
        })
        .on_menu_event(|app, event| {
            let Some(window) = app.get_webview_window("main") else {
                return;
            };
            let result = match event.id().as_ref() {
                RELOAD => window.reload(),
                HOME => window.navigate(MISSKEY_URL.clone()),
                _ => return,
            };
            if let Err(error) = result {
                eprintln!("failed to navigate main window: {error}");
            }
        })
        .setup(|app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(MISSKEY_URL.clone()))
                .title(APP_TITLE)
                .zoom_hotkeys_enabled(true)
                .inner_size(1320.0, 860.0)
                .min_inner_size(920.0, 640.0)
                .resizable(true)
                .on_document_title_changed(|window, title| {
                    let trimmed = title.trim();
                    let next_title = if trimmed.is_empty() {
                        APP_TITLE
                    } else {
                        trimmed
                    };
                    if let Err(error) = window.set_title(next_title) {
                        eprintln!("failed to update window title: {error}");
                    }
                })
                .on_navigation(allow_navigation)
                .on_new_window(|url, _features| {
                    if allow_navigation(&url) {
                        NewWindowResponse::Allow
                    } else {
                        NewWindowResponse::Deny
                    }
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_urls(expected: Destination, urls: &[&str]) {
        for input in urls {
            assert_eq!(
                destination(&Url::parse(input).unwrap()),
                expected,
                "{input}"
            );
        }
    }

    #[test]
    fn keeps_misskey_pages_in_app() {
        check_urls(
            Destination::Webview,
            &[
                "https://misskey.io/",
                "https://MISSKEY.IO:443/notes/abc?mode=detail#reply",
            ],
        );
    }

    #[test]
    fn opens_other_web_origins_in_browser() {
        check_urls(
            Destination::Browser,
            &[
                "http://misskey.io/",
                "https://misskey.io:8443/",
                "https://sub.misskey.io/",
                "https://misskey.io.example.org/",
                "https://example.org/?next=https://misskey.io",
            ],
        );
    }

    #[test]
    fn blocks_credentials_and_non_web_links() {
        check_urls(
            Destination::Blocked,
            &[
                "https://misskey.io@example.org/",
                "https://user:pass@misskey.io/",
                "mailto:user@example.org",
                "file:///tmp/index.html",
                "data:text/plain,hello",
                "javascript:void(0)",
                "blob:https://misskey.io/abc",
            ],
        );
    }
}
