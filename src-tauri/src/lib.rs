#[macro_use]
mod applog;
mod art;
mod backup;
mod collections;
mod compat;
mod games;
mod installer;
mod launcher;
mod legacy;
mod library;
mod music;
mod news;
mod setup;
mod vita;
mod registry;
mod remote;
mod secrets;
mod verify;
mod addons;
mod saves;
mod shots;

use tauri::{Emitter, Manager};

#[tauri::command]
fn get_registry(app: tauri::AppHandle) -> Result<registry::Registry, String> {
    registry::load(&app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .manage(games::CopyState::default())
        .manage(verify::VerifyState::default())
        .manage(installer::Installing::default())
        .manage(library::LastScan::default())
        .manage(launcher::Running::default())
        .setup(|app| {
            applog::init(app.handle());
            music::seed_builtin(app.handle());
            addons::apply_hosts(app.handle());
            let db = library::open(app.handle())?;
            secrets::migrate(&db, "steamgriddb", "steamgriddb_key");
            launcher::recover_sessions(&db)?;
            app.manage(db.clone());
            // Scan the ROM folders once at every launch, in the background.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(art::worker(handle.clone(), db.clone()));
            std::thread::spawn(move || {
                if let Err(err) = library::rescan_blocking(&handle, &db) {
                    crate::applog!("[scan] {err}");
                    let _ = handle.emit("scan-error", err);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_registry,
            installer::list_emulators,
            installer::install_emulator,
            installer::emulator_sizes,
            installer::launch_emulator,
            installer::uninstall_emulator,
            library::list_games,
            library::list_unassigned,
            library::last_scan,
            library::get_rom_folders,
            games::import_paths,
            library::add_rom_folder,
            library::remove_rom_folder,
            library::rescan,
            games::assign_system,
            library::dismiss_unassigned,
            library::remove_game,
            launcher::play_game,
            launcher::running_games,
            art::get_art_settings,
            art::set_steamgriddb_key,
            art::retry_art,
            art::set_art_from_file,
            art::get_cover,
            collections::set_favorite,
            collections::list_collections,
            collections::create_collection,
            collections::rename_collection,
            collections::delete_collection,
            collections::list_collection_members,
            collections::set_game_in_collection,
            collections::get_game_details,
            collections::save_overrides,
            installer::check_updates,
            news::open_about_link,
            remote::refresh_remote,
            remote::remote_status,
            compat::get_compat_notes,
            music::list_music_packs,
            music::get_track,
            music::open_music_folder,
            music::add_music_pack,
            music::remove_music_pack,
            backup::backup_preview,
            backup::backup_run,
            backup::backup_info,
            backup::restore_run,
            saves::list_saves,
            saves::snapshot_create,
            saves::snapshot_restore,
            saves::snapshot_delete,
            saves::open_saves_folder,
            shots::list_screenshots,
            shots::get_screenshot,
            shots::show_screenshot,
            applog::get_app_info,
            applog::open_logs_folder,
            applog::log_frontend_error,
            library::list_removed_games,
            library::restore_game,
            news::get_news,
            news::open_news_link,
            setup::check_setup,
            setup::open_setup_folder,
            games::get_games_folder,
            games::set_games_folder,
            games::open_games_folder,
            games::cancel_copy,
            verify::verify_games,
            verify::cancel_verify,
            verify::get_verification,
            verify::get_game_info,
            verify::use_official_names,
            installer::set_own_program,
            installer::open_emulator_homepage,
            addons::list_addons,
            addons::preview_addon,
            addons::install_addon,
            addons::set_addon_enabled,
            addons::remove_addon,
            addons::active_theme,
            art::cover_candidates,
            art::set_cover_from_url,
            games::get_organize_mode,
            games::set_organize_mode,
            games::plan_organize,
            games::organize_games,
            games::plan_originals,
            games::remove_originals,
            games::delete_removed_game,
            games::delete_all_removed,
            games::list_ignored_files,
            games::clear_ignored_files,
            legacy::legacy_status,
            legacy::legacy_backup,
            legacy::legacy_remove,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Trayload");
}
