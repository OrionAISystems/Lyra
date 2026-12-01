mod audio;
mod benchmark;
mod clipboard;
mod commands;
mod cursor_context;
mod domain;
mod native_nemo;
mod personalization;
mod quantities;
mod runtime;
mod saved_items;
mod seasonal_themes;
mod settings;
pub(crate) mod streaming;
mod transcription;
mod tray;
mod updater;
mod usage;
mod windows;

#[cfg(feature = "regression-bench")]
#[path = "../../benchmarks/transcription/runner.rs"]
pub mod regression_bench;

use std::sync::{Arc, Mutex};

use tauri::{Manager, RunEvent, WindowEvent};
use tracing_subscriber::EnvFilter;

use crate::audio::CpalAudioCapture;
use crate::commands::AppState;
use crate::personalization::PersonalizationStore;
use crate::runtime::RuntimeManager;
use crate::saved_items::SavedItemStore;
use crate::seasonal_themes::SeasonalThemeManager;
use crate::settings::SettingsStore;
use crate::transcription::TranscriptionRouter;
use crate::updater::UpdateManager;
use crate::usage::UsageStatsStore;

pub fn run() {
    cursor_context::initialize();
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("lyra=info")),
        )
        .compact()
        .try_init();

    let builder =
        tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            #[cfg(target_os = "linux")]
            if argv.iter().any(|arg| arg == "--dictate") {
                commands::toggle_wayland_dictation(app);
                return;
            }
            let _ = argv;
            if let Some(settings) = app.get_webview_window("settings") {
                let _ = settings.show();
                let _ = settings.set_focus();
            }
        }));
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    builder
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Focused(true)) {
                if let Some(theme_manager) = window.try_state::<SeasonalThemeManager>() {
                    theme_manager.on_resume();
                }
            }
            if window.label() == "settings" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if let Some(state) = window.try_state::<Arc<Mutex<AppState>>>() {
                        if let Ok(mut state) = state.lock() {
                            state.stop_microphone_test(true);
                        }
                    }
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            let settings = SettingsStore::load(app.handle());
            let theme_manager = SeasonalThemeManager::new(app.handle(), &settings.get());
            app.manage(theme_manager.clone());
            let runtime = RuntimeManager::new(app.handle());
            let personalization =
                PersonalizationStore::load(app.handle(), settings.get().corrections);
            let audio = Arc::new(CpalAudioCapture::new());
            let router = TranscriptionRouter::new(runtime.clone());
            let updater = UpdateManager::new(app.handle());
            let usage = UsageStatsStore::new(app.handle());
            let saved_items = SavedItemStore::new(saved_items::local_root(app.handle()));
            let state = AppState::new(
                settings,
                runtime,
                audio,
                router,
                updater,
                app.handle().clone(),
                usage,
                personalization,
                saved_items,
            );
            app.manage(Arc::new(Mutex::new(state)));
            commands::initialize(app.handle())?;
            #[cfg(target_os = "linux")]
            if std::env::args().any(|arg| arg == "--dictate") {
                commands::toggle_wayland_dictation(app.handle());
            }
            theme_manager.start();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::get_hotkey_status,
            commands::get_scratchpad_hotkey_status,
            commands::retry_hotkey,
            commands::save_settings,
            commands::set_shortcut_recording,
            commands::get_theme_status,
            commands::get_theme_content,
            commands::refresh_themes,
            commands::get_runtime_status,
            commands::get_model_runtime_status,
            commands::list_displays,
            commands::get_bar_placement_status,
            commands::get_usage_stats,
            commands::reset_usage_stats,
            commands::get_personalization,
            commands::save_personalization,
            commands::get_setup_artifacts,
            commands::get_setup_progress,
            commands::start_setup_artifact,
            commands::cancel_setup_artifact,
            commands::get_update_status,
            commands::check_for_updates,
            commands::install_update,
            commands::defer_update,
            commands::get_session_snapshot,
            commands::list_audio_devices,
            commands::start_microphone_test,
            commands::stop_microphone_test,
            commands::get_benchmark_result,
            commands::run_benchmark,
            commands::start_dictation,
            commands::stop_dictation,
            commands::cancel_dictation,
            commands::copy_last_transcript,
            commands::list_history,
            commands::get_history_item,
            commands::delete_history_item,
            commands::clear_history,
            commands::promote_history_item,
            commands::list_scratchpad,
            commands::get_scratchpad_item,
            commands::delete_scratchpad_item,
            commands::set_scratchpad_pinned,
            commands::copy_saved_item,
            commands::paste_saved_item,
            commands::start_scratchpad,
            commands::stop_scratchpad,
            commands::has_openai_credential,
            commands::save_openai_credential,
            commands::clear_openai_credential,
            commands::show_settings,
            commands::hide_bar,
            commands::set_bar_menu_visible,
            commands::quit_lyra
        ])
        .build(tauri::generate_context!())
        .expect("error while building Lyra")
        .run(|app_handle, event| match event {
            RunEvent::ExitRequested { .. } => {
                let state = app_handle.state::<Arc<Mutex<AppState>>>().inner().clone();
                if let Ok(mut guard) = state.lock() {
                    guard.shutdown();
                };
            }
            RunEvent::Resumed => {
                if let Some(theme_manager) = app_handle.try_state::<SeasonalThemeManager>() {
                    theme_manager.on_resume();
                }
            }
            _ => {}
        });
}
