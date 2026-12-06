use nioxs_sdk::{
    DevicePref, GenerateOpts, GenerateSummary, LoadedModel, NioSdk, PullResult,
    catalog::CatalogEntry, memory::MinkMemory,
};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::Mutex;

pub struct AppState {
    sdk: Arc<Mutex<Option<NioSdk>>>,
}

fn default_models_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".nioxs")
        .join("models")
}

#[tauri::command]
async fn nio_init(
    state: State<'_, AppState>,
    models_dir: Option<String>,
    device_pref: Option<DevicePref>,
) -> Result<(), String> {
    let dir = models_dir.map(PathBuf::from).unwrap_or_else(default_models_dir);
    let sdk = NioSdk::init(dir, device_pref.unwrap_or_default()).map_err(|e| e.to_string())?;
    *state.sdk.lock().await = Some(sdk);
    Ok(())
}

#[tauri::command]
async fn nio_catalog(state: State<'_, AppState>) -> Result<Vec<CatalogEntry>, String> {
    let guard = state.sdk.lock().await;
    let sdk = guard.as_ref().ok_or("SDK not initialized")?;
    Ok(sdk.catalog())
}

#[tauri::command]
async fn nio_pull(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<PullResult, String> {
    let guard = state.sdk.lock().await;
    let sdk = guard.as_ref().ok_or("SDK not initialized")?;
    sdk.pull(&id, move |progress| {
        let _ = app.emit("nio-pull-progress", progress);
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn nio_load(
    state: State<'_, AppState>,
    tier: String,
    lora: Option<String>,
) -> Result<LoadedModel, String> {
    let mut guard = state.sdk.lock().await;
    let sdk = guard.as_mut().ok_or("SDK not initialized")?;
    sdk.load(&tier, lora.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
async fn nio_unload(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.sdk.lock().await;
    if let Some(sdk) = guard.as_mut() {
        sdk.unload();
    }
    Ok(())
}

#[tauri::command]
async fn nio_generate(
    app: AppHandle,
    state: State<'_, AppState>,
    prompt: String,
    opts: Option<GenerateOpts>,
) -> Result<GenerateSummary, String> {
    let mut guard = state.sdk.lock().await;
    let sdk = guard.as_mut().ok_or("SDK not initialized")?;
    sdk.generate_stream(&prompt, opts.unwrap_or_default(), move |token| {
        let _ = app.emit("nio-token", token);
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn nio_teach(
    state: State<'_, AppState>,
    trigger: String,
    fact: String,
) -> Result<MinkMemory, String> {
    let guard = state.sdk.lock().await;
    let sdk = guard.as_ref().ok_or("SDK not initialized")?;
    sdk.teach(&trigger, &fact).map_err(|e| e.to_string())
}

#[tauri::command]
async fn nio_memories(state: State<'_, AppState>) -> Result<Vec<MinkMemory>, String> {
    let guard = state.sdk.lock().await;
    let sdk = guard.as_ref().ok_or("SDK not initialized")?;
    Ok(sdk.memories())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            sdk: Arc::new(Mutex::new(None)),
        })
        .invoke_handler(tauri::generate_handler![
            nio_init,
            nio_catalog,
            nio_pull,
            nio_load,
            nio_unload,
            nio_generate,
            nio_teach,
            nio_memories,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Nio Desktop");
}
