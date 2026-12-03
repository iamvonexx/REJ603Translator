// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

use slint::{BorrowedOpenGLTextureBuilder, Weak};

use std::cell::Cell;

use std::cell::RefCell;

use std::cell::Ref;

use std::rc::Rc;

slint::include_modules!();



fn main() -> Result<(), Box<dyn Error>> {
    let ui: AppWindow = AppWindow::new().unwrap();

    let ui_handle:Weak<AppWindow> = ui.as_weak();

    let mut ct_wahl: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));

    let mut sw_wahl: Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let ct: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();

    let sw: Rc<Cell<usize>> = sw_wahl.clone();


    let ct_wahl_1: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT1_toggle(move |bool:bool| {
        let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_1.borrow_mut();
        v.clear();
        v.extend([8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28]);
    });

    let ct_wahl_2: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT2_toggle(move |bool:bool| {
        let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_2.borrow_mut();
        v.clear();
        v.extend([16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 40, 44, 48, 52, 56]);
    });

    let ct_wahl_3: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT3_toggle(move |bool:bool| {
        let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_3.borrow_mut();
        v.clear();
        v.extend([32, 36, 40, 44, 48, 52, 56, 60, 64, 68, 72, 80, 88, 96, 104, 112]);
    });

    let ct_wahl_4: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT4_toggle(move |bool:bool| {
        let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_4.borrow_mut();
        v.clear();
        v.extend([64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 160, 176, 192, 208, 224]);
    });

    let ct_wahl_5: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT5_toggle(move |bool:bool| {
        let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_5.borrow_mut();
        v.clear();
        v.extend([128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 228, 320, 352, 384, 416, 448]);
    });


    let sw_s1 = sw_wahl.clone();
    ui.on_S1_toggle(move |bool:bool| {
        sw_s1.set(sw_s1.get() + 1);
    });

    let sw_s2 = sw_wahl.clone();
    ui.on_S2_toggle(move |bool:bool| {
        sw_s2.set(sw_s2.get() + 2);
    });

    let sw_s3 = sw_wahl.clone();
    ui.on_S3_toggle(move |bool:bool| {
        sw_s3.set(sw_s3.get() + 4);
    });

    let sw_s4 = sw_wahl.clone();
    ui.on_S4_toggle(move |bool:bool| {
        sw_s4.set(sw_s4.get() + 8);
    });

//    println!("{}", ct_wahl.borrow()[sw_wahl as usize]);
//    let ui_handle = ui.as_weak();
//    match ct_wahl.borrow().get(sw_wahl) {
//        Some(wert) => println!("{}", wert),
//        None => println!("Kein Wert an Index {}", sw_wahl),
//    }

//    ui.set_iNenn(ct_wahl.borrow().get(sw_wahl));

    //if let Some(&wert) = ct_wahl.borrow().get(sw_wahl) {
    //    ui.set_i_nenn(wert);
    //}

    ui.on_update_clicked(move || {
        let ui: AppWindow = ui_handle.upgrade().unwrap();
            let idx: usize = sw.get();
            let werte: Ref<Vec<i32>> = ct.borrow();            // Ref<Vec<i32>>
            if let Some(&wert) = werte.get(idx) {
                ui.set_i_nenn(wert);
            }
    });

    ui.run()?;

    Ok(())
}
