use tauri::{webview::WebviewBuilder, LogicalPosition, LogicalSize, Manager, WebviewUrl};
use url::Url;

fn normalize_url(input: &str) -> Result<Url, String> {
    let value = input.trim();
    if value.is_empty() {
        return Err("Address cannot be empty".into());
    }

    let candidate = if value.contains("://") {
        value.to_string()
    } else if value == "localhost"
        || value.starts_with("localhost:")
        || value.starts_with("127.0.0.1")
    {
        format!("http://{value}")
    } else if value.contains('.') && !value.chars().any(char::is_whitespace) {
        format!("https://{value}")
    } else {
        let query = url::form_urlencoded::byte_serialize(value.as_bytes()).collect::<String>();
        format!("https://www.google.com/search?q={query}")
    };

    Url::parse(&candidate).map_err(|error| format!("Invalid address: {error}"))
}

#[tauri::command]
fn navigate(app: tauri::AppHandle, url: String) -> Result<(), String> {
    let parsed = normalize_url(&url)?;
    app.get_webview("browser")
        .ok_or("Browser view is not available")?
        .navigate(parsed)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn reload(app: tauri::AppHandle) -> Result<(), String> {
    app.get_webview("browser")
        .ok_or("Browser view is not available")?
        .reload()
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn go_back(app: tauri::AppHandle) -> Result<(), String> {
    app.get_webview("browser")
        .ok_or("Browser view is not available")?
        .eval("history.back()")
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn go_forward(app: tauri::AppHandle) -> Result<(), String> {
    app.get_webview("browser")
        .ok_or("Browser view is not available")?
        .eval("history.forward()")
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn set_browser_bounds(app: tauri::AppHandle, top: f64, visible: bool) -> Result<(), String> {
    let window = app.get_window("main").ok_or("Main window is not available")?;
    let size = window.inner_size().map_err(|error| error.to_string())?;
    let scale = window.scale_factor().map_err(|error| error.to_string())?;
    let webview = app.get_webview("browser").ok_or("Browser view is not available")?;

    if !visible {
        webview.set_position(LogicalPosition::new(0.0, 0.0)).map_err(|error| error.to_string())?;
        return webview.set_size(LogicalSize::new(1.0, 1.0)).map_err(|error| error.to_string());
    }

    webview
        .set_position(LogicalPosition::new(0.0, top))
        .map_err(|error| error.to_string())?;
    webview
        .set_size(LogicalSize::new(
            size.width as f64 / scale,
            (size.height as f64 / scale - top).max(0.0),
        ))
        .map_err(|error| error.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = tauri::Window::builder(app, "main")
                .title("Open Rust Browser")
                .inner_size(1180.0, 780.0)
                .min_inner_size(720.0, 520.0)
                .center()
                .build()?;

            // The remote browser view is created first so the transparent app UI
            // can sit above it and keep the toolbar visible while browsing.
            let start_url = Url::parse("https://www.google.com").expect("valid start URL");
            window.add_child(
                WebviewBuilder::new("browser", WebviewUrl::External(start_url)),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(1.0, 1.0),
            )?;

            let app_size = window.inner_size()?;
            let scale = window.scale_factor()?;
            window.add_child(
                WebviewBuilder::new("main", WebviewUrl::App("index.html".into()))
                    .transparent(true),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(
                    app_size.width as f64 / scale,
                    app_size.height as f64 / scale,
                ),
            )?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            navigate,
            reload,
            go_back,
            go_forward,
            set_browser_bounds
        ])
        .run(tauri::generate_context!())
        .expect("error while running Open Rust Browser");
}
