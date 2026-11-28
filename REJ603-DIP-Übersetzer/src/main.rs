// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

slint::include_modules!();



fn main() -> Result<(), Box<dyn Error>> {
    let ui: AppWindow = AppWindow::new().unwrap();

    let ui_handle = ui.as_weak();

    let mut ct_wahl: Vec<i32> = Vec::new();

    let mut sw_wahl = 0;

    ui.on_CT1_toggle(move |bool| {
        ct_wahl.clear();
        ct_wahl.extend(8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28);
    });

    ui.on_CT2_toggle(move |bool| {
        ct_wahl.clear();
        ct_wahl.extend(16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 40, 44, 48, 52, 56);
    });

    ui.on_CT3_toggle(move |bool| {
        ct_wahl.clear();
        ct_wahl.extend(32, 36, 40, 44, 48, 52, 56, 60, 64, 68, 72, 80, 88, 96, 104, 112);
    });

    ui.on_CT4_toggle(move |bool| {
        ct_wahl.clear();
        ct_wahl.extend(64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 160, 176, 192, 208, 224);
    });

    ui.on_CT5_toggle(move |bool| {
        ct_wahl.clear();
        ct_wahl.extend(128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 228, 320, 352, 384, 416, 448);
    });


    ui.on_S1_toggle(move |bool| {
        mut zahl +=1;
    });

//    let ui_handle = ui.as_weak();

    ui.run()?;

    Ok(())
}
