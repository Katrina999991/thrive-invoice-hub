use std::path::Path;
use tauri::Manager;

fn is_allowed_external_url(url: &str) -> bool {
  url.starts_with("https://github.com/")
    || url.starts_with("https://www.github.com/")
    || url == "https://gestionflow.net"
    || url.starts_with("https://gestionflow.net/")
    || url == "https://www.gestionflow.net"
    || url.starts_with("https://www.gestionflow.net/")
}

#[tauri::command]
fn save_pdf_to_downloads(
  app: tauri::AppHandle,
  filename: String,
  bytes: Vec<u8>,
) -> Result<String, String> {
  let safe_filename = Path::new(&filename)
    .file_name()
    .and_then(|name| name.to_str())
    .filter(|name| !name.is_empty() && *name != "." && *name != "..")
    .ok_or_else(|| "invalid PDF filename".to_string())?;

  let downloads_dir = app
    .path()
    .download_dir()
    .map_err(|error| format!("could not find downloads directory: {error}"))?;
  std::fs::create_dir_all(&downloads_dir)
    .map_err(|error| format!("could not create downloads directory: {error}"))?;

  let destination = downloads_dir.join(safe_filename);
  std::fs::write(&destination, bytes)
    .map_err(|error| format!("could not save PDF: {error}"))?;

  destination
    .to_str()
    .map(str::to_owned)
    .ok_or_else(|| "saved PDF path is invalid".to_string())
}

#[tauri::command]
fn open_saved_path(app: tauri::AppHandle, path: String, folder: bool) -> Result<(), String> {
  let downloads_dir = app
    .path()
    .download_dir()
    .map_err(|error| format!("could not find downloads directory: {error}"))?;
  let downloads_dir = std::fs::canonicalize(downloads_dir)
    .map_err(|error| format!("could not resolve downloads directory: {error}"))?;
  let requested_path = std::fs::canonicalize(&path)
    .map_err(|error| format!("could not resolve saved path: {error}"))?;
  let path_to_open = if folder {
    requested_path.parent().unwrap_or(&requested_path).to_path_buf()
  } else {
    requested_path
  };

  if !path_to_open.starts_with(&downloads_dir) {
    return Err("path is outside the downloads directory".into());
  }

  #[cfg(target_os = "windows")]
  std::process::Command::new("explorer")
    .arg(&path_to_open)
    .spawn()
    .map_err(|error| error.to_string())?;

  #[cfg(target_os = "macos")]
  std::process::Command::new("open")
    .arg(&path_to_open)
    .spawn()
    .map_err(|error| error.to_string())?;

  #[cfg(target_os = "linux")]
  std::process::Command::new("xdg-open")
    .arg(&path_to_open)
    .spawn()
    .map_err(|error| error.to_string())?;

  Ok(())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
  if !is_allowed_external_url(&url) {
    return Err("url host is not allowed".into());
  }

  #[cfg(target_os = "windows")]
  {
    std::process::Command::new("cmd")
      .args(["/C", "start", "", &url])
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[cfg(target_os = "macos")]
  {
    std::process::Command::new("open")
      .arg(&url)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[cfg(target_os = "linux")]
  {
    std::process::Command::new("xdg-open")
      .arg(&url)
      .spawn()
      .map_err(|e| e.to_string())?;
    return Ok(());
  }

  #[allow(unreachable_code)]
  Err("unsupported platform".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  // Some Fedora KDE/Wayland GPU drivers fail to create WebKit DMA-BUF
  // buffers, resulting in a blank window. Disable that renderer for Linux;
  // WebKit will use its compatible fallback renderer instead.
  #[cfg(target_os = "linux")]
  std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");

  tauri::Builder::default()
    .plugin(tauri_plugin_http::init())
    .plugin(
      tauri_plugin_log::Builder::default()
        .level(log::LevelFilter::Info)
        .build(),
    )
    .invoke_handler(tauri::generate_handler![open_external_url, save_pdf_to_downloads, open_saved_path])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
