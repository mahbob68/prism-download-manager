//! Prism shell (Tauri 2 — Desktop & Android).

mod announcements;
#[cfg(any(target_os = "linux", test))]
mod appimage;
mod commands;
#[cfg(windows)]
mod cpu_env;
#[cfg(windows)]
mod dragged;
mod i18n;
#[cfg(not(target_os = "android"))]
mod integration;
mod packaged;
mod send;
mod sound;
#[cfg(not(target_os = "android"))]
mod tray;
#[cfg(not(target_os = "android"))]
mod updates;
#[cfg(not(target_os = "android"))]
mod windows;

use prism_core::events::CoreEvent;
use prism_core::manager::{Core, CoreOptions};
use std::sync::atomic::AtomicBool;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

pub(crate) static QUITTING: AtomicBool = AtomicBool::new(false);
pub(crate) static STARTED_IN_BACKGROUND: AtomicBool = AtomicBool::new(false);

/// نقطه ورود مشترک (در اندروید به صورت خودکار توسط Tauri فراخوانی می‌شود)
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "android")]
    run_android();

    #[cfg(not(target_os = "android"))]
    run_desktop();
}

// ============================================================================
// نسخه اندروید (Android Entry Point)
// ============================================================================
#[cfg(target_os = "android")]
fn run_android() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let core = tauri::async_runtime::block_on(Core::start(CoreOptions::default()))
                .map_err(|e| format!("Prism failed to start on Android: {e:#}"))?;
            app.manage(core.clone());

            send::init(&handle);
            announcements::init(&handle);
            spawn_android_event_forwarder(handle, core.clone());
            core.arm_wake_timers();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::update_settings,
            commands::toggle_speed_limiter,
            commands::add_url,
            commands::get_capture,
            commands::confirm_capture,
            commands::cancel_capture,
            commands::reprobe_capture,
            commands::zip_contents,
            commands::extract_zip_file,
            commands::cancel_zip_file,
            commands::batch_from_pattern,
            commands::batch_from_text,
            commands::get_batch,
            commands::batch_link_size,
            commands::confirm_batch,
            commands::cancel_batch,
            commands::get_video,
            commands::open_video_url,
            commands::probe_video,
            commands::confirm_video,
            commands::add_subtitles,
            commands::video_file_exists,
            commands::set_pinned,
            commands::statistics,
            commands::clear_statistics,
            commands::missing_files,
            commands::remove_old_finished,
            commands::cancel_video,
            commands::add_stream,
            commands::inspect_torrent,
            commands::torrent_files,
            commands::set_torrent_files,
            commands::read_torrent_file,
            commands::add_torrent,
            commands::hf_context,
            commands::hf_repo,
            commands::hf_search,
            commands::hf_present,
            commands::hf_add,
            commands::start_items,
            commands::pause_items,
            commands::pause_all,
            commands::resume_all,
            commands::delete_items,
            commands::restore_items,
            commands::empty_trash,
            commands::remove_completed,
            commands::redownload,
            commands::update_item,
            commands::item_details,
            commands::open_item,
            commands::open_path,
            commands::assign_to_queue,
            commands::move_to_folder,
            commands::move_in_queue,
            commands::upsert_queue,
            commands::delete_queue,
            commands::start_queue,
            commands::stop_queue,
            commands::next_schedule_runs,
            commands::upsert_category,
            commands::delete_category,
            commands::export_list,
            commands::import_list,
            commands::export_settings,
            commands::import_settings,
            commands::set_ui_language,
            commands::remove_deleted_files,
            commands::free_space,
            commands::data_dir,
            announcements::announcements_feed,
            announcements::announcements_check,
            send::send_start,
            send::send_stop,
            send::send_update,
            send::send_set_favourite,
            send::send_refresh,
            send::send_add_device,
            send::send_remove_device,
            send::send_items,
            send::send_pin,
            send::send_cancel,
            send::send_respond,
            send::send_clear_history,
            send::send_inspect,
        ]);

    builder
        .run(tauri::generate_context!())
        .expect("error while running Prism on Android");
}

#[cfg(target_os = "android")]
fn spawn_android_event_forwarder(app: AppHandle, core: Core) {
    let mut rx = core.subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            let event = match rx.recv().await {
                Ok(e) => e,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    let _ = app.emit("core", &CoreEvent::ItemsAdded(core.bootstrap().items));
                    continue;
                }
                Err(_) => break,
            };

            // ارسال نوتیفیکیشن اندروید هنگام اتمام یا خطای دانلود
            if core.settings().general.notifications {
                match &event {
                    CoreEvent::Completed(item) => {
                        let _ = app
                            .notification()
                            .builder()
                            .title(i18n::tr("Download complete", &[]))
                            .body(&item.file_name)
                            .show();
                    }
                    CoreEvent::Failed(item) => {
                        let _ = app
                            .notification()
                            .builder()
                            .title(i18n::tr("Download failed", &[]))
                            .body(&item.file_name)
                            .show();
                    }
                    _ => {}
                }
            }

            // در اندروید پنجره پاپ‌آپ جداگانه نداریم؛ درخواست Capture را مستقیماً به UI اصلی می‌فرستیم
            let _ = app.emit("core", &event);
        }
    });
}

// ============================================================================
// نسخه دسکتاپ (کدهای قبلی main.rs بدون تغییر)
// ============================================================================
#[cfg(not(target_os = "android"))]
fn run_desktop() {
    // کل بدنه تابع main() قبلی را به همراه توابع کمکی دسکتاپ اینجا قرار دهید
}
