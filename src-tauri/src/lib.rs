use once_cell::sync::OnceCell;
use runner::RpcStatusPayload;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use tauri::{path::BaseDirectory, AppHandle, Emitter, Manager};

mod rpc;
mod runner;

static DISCORD_CLIENT: OnceCell<Mutex<Option<rpc::Client>>> = OnceCell::new();

fn client_slot() -> &'static Mutex<Option<rpc::Client>> {
    DISCORD_CLIENT.get_or_init(|| Mutex::new(None))
}

fn sanitize_subpath(rel_path: &str) -> Result<PathBuf, String> {
    let mut clean = PathBuf::new();
    for component in Path::new(rel_path).components() {
        match component {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("Unsafe path component in '{}'", rel_path));
            }
        }
    }
    Ok(clean)
}

fn sanitize_exe_name(executable_name: &str) -> Result<String, String> {
    let candidate = Path::new(executable_name)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Invalid executable name".to_string())?;

    if candidate.contains("..") || candidate.contains('/') || candidate.contains('\\') {
        return Err("Executable name must be a plain file name".to_string());
    }

    if candidate.to_ascii_lowercase().ends_with(".exe") {
        Ok(candidate.to_string())
    } else {
        Ok(format!("{}.exe", candidate))
    }
}

fn parse_app_id(app_id: &str) -> Result<u64, String> {
    let trimmed = app_id.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("Invalid app_id '{}'", app_id));
    }
    trimmed
        .parse::<u64>()
        .map_err(|e| format!("Failed to parse app_id '{}': {}", app_id, e))
}

fn games_root_dir(handle: &AppHandle) -> Result<PathBuf, String> {
    let app_local = handle
        .path()
        .resolve("games", BaseDirectory::AppLocalData)
        .map_err(|e| format!("Failed to resolve AppLocalData games directory: {}", e))?;
    Ok(app_local)
}

fn build_game_folder_path(
    handle: &AppHandle,
    rel_path: &str,
    app_id: &str,
) -> Result<PathBuf, String> {
    let parsed_id = parse_app_id(app_id)?;
    let safe_sub = sanitize_subpath(rel_path)?;
    let root = games_root_dir(handle)?;
    Ok(root.join(parsed_id.to_string()).join(safe_sub))
}

fn resolve_runner_exe(handle: &AppHandle) -> Result<PathBuf, String> {
    let path = handle
        .path()
        .resolve("resources/dummy-runner.exe", BaseDirectory::Resource)
        .map_err(|e| format!("Failed to resolve dummy-runner.exe resource: {}", e))?;

    if !path.exists() {
        return Err(format!(
            "Bundled runner not found at {:?}. Build dummy-runner first.",
            path
        ));
    }

    Ok(path)
}

#[tauri::command(rename_all = "snake_case")]
async fn create_fake_game(
    handle: AppHandle,
    path: String,
    executable_name: String,
    app_id: String,
) -> Result<String, String> {
    let exe_file = sanitize_exe_name(&executable_name)?;
    let game_dir = build_game_folder_path(&handle, &path, &app_id)?;
    let template_exe = resolve_runner_exe(&handle)?;

    fs::create_dir_all(&game_dir)
        .map_err(|e| format!("Failed to create game folder {:?}: {}", game_dir, e))?;

    let target_exe = game_dir.join(&exe_file);
    fs::copy(&template_exe, &target_exe)
        .map_err(|e| format!("Failed to copy runner to {:?}: {}", target_exe, e))?;

    Ok(target_exe.to_string_lossy().into_owned())
}

#[tauri::command(rename_all = "snake_case")]
async fn run_background_process(
    handle: AppHandle,
    name: String,
    path: String,
    executable_name: String,
    app_id: String,
    start_hidden: Option<bool>,
) -> Result<String, String> {
    let exe_file = sanitize_exe_name(&executable_name)?;
    let game_dir = build_game_folder_path(&handle, &path, &app_id)?;
    let target_exe = game_dir.join(&exe_file);

    if !target_exe.exists() {
        return Err(format!(
            "Executable {:?} does not exist yet. Create the fake game first.",
            target_exe
        ));
    }

    let safe_title = if name.trim().is_empty() {
        exe_file.clone()
    } else {
        name.trim().to_string()
    };

    let mut cmd = Command::new(&target_exe);
    cmd.current_dir(&game_dir).arg("--title").arg(&safe_title);

    if start_hidden.unwrap_or(false) {
        cmd.arg("--tray");
    }

    cmd.spawn()
        .map_err(|e| format!("Failed to launch {:?}: {}", target_exe, e))?;

    Ok(format!("Started {}", exe_file))
}

#[tauri::command(rename_all = "snake_case")]
async fn stop_process(executable_name: String) -> Result<String, String> {
    let exe_file = sanitize_exe_name(&executable_name)?;

    let output = Command::new("taskkill")
        .args(["/F", "/IM", &exe_file])
        .output()
        .map_err(|e| format!("Failed to run taskkill: {}", e))?;

    if output.status.success() {
        Ok(format!("Stopped {}", exe_file))
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            Err(format!("No running process named {} found", exe_file))
        } else {
            Err(stderr)
        }
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn connect_discord_rpc(handle: AppHandle, activity_json: String) -> Result<(), String> {
    let parsed = runner::parse_activity_json(&activity_json)?;
    let app_id_str = parsed.app_id.clone();

    let previous_client = {
        let mut guard = client_slot()
            .lock()
            .map_err(|_| "Discord RPC state lock poisoned".to_string())?;
        guard.take()
    };

    if let Some(existing) = previous_client {
        let _ = existing.discord.clear_activity().await;
        existing.discord.disconnect().await;
    }

    let _ = handle.emit(
        "rpc_status",
        RpcStatusPayload {
            app_id: app_id_str.clone(),
            connected: false,
            username: None,
            error: None,
        },
    );

    match runner::set_activity(&activity_json).await {
        Ok(client) => {
            let username = Some(client.user.username.clone());
            {
                let mut guard = client_slot()
                    .lock()
                    .map_err(|_| "Discord RPC state lock poisoned".to_string())?;
                *guard = Some(client);
            }

            let _ = handle.emit(
                "rpc_status",
                RpcStatusPayload {
                    app_id: app_id_str,
                    connected: true,
                    username,
                    error: None,
                },
            );
            Ok(())
        }
        Err(err) => {
            let _ = handle.emit(
                "rpc_status",
                RpcStatusPayload {
                    app_id: app_id_str,
                    connected: false,
                    username: None,
                    error: Some(err.clone()),
                },
            );
            Err(err)
        }
    }
}

#[tauri::command(rename_all = "snake_case")]
async fn disconnect_discord_rpc(handle: AppHandle) -> Result<(), String> {
    let client_opt = {
        let mut guard = client_slot()
            .lock()
            .map_err(|_| "Discord RPC state lock poisoned".to_string())?;
        guard.take()
    };

    if let Some(client) = client_opt {
        let _ = client.discord.clear_activity().await;
        client.discord.disconnect().await;
    }

    let _ = handle.emit(
        "rpc_status",
        RpcStatusPayload {
            app_id: String::new(),
            connected: false,
            username: None,
            error: None,
        },
    );

    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn fetch_gamelist_from_discord() -> Result<String, String> {
    let client = tauri_plugin_http::reqwest::Client::new();
    let resp = client
        .get("https://discord.com/api/v10/applications/detectable")
        .send()
        .await
        .map_err(|e| format!("Network error fetching detectable games: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Discord API returned HTTP {}", resp.status()));
    }

    resp.text()
        .await
        .map_err(|e| format!("Failed reading Discord response body: {}", e))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            create_fake_game,
            run_background_process,
            stop_process,
            connect_discord_rpc,
            disconnect_discord_rpc,
            fetch_gamelist_from_discord
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}