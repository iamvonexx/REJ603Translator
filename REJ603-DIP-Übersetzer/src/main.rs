// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

//use slint::{Weak};

use std::cell::Cell;

use std::cell::RefCell;

use std::cell::Ref;

use std::rc::Rc;

slint::include_modules!();



fn main() -> Result<(), Box<dyn Error>> {
    let ui: AppWindow = AppWindow::new().unwrap();
    
    //let ui_handle:Weak<AppWindow> = ui.as_weak();

    let ct_wahl: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec![8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28]));

    let ausloesezeit_i_groesser: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec![0.05, 0.07, 0.1, 0.15, 0.2, 0.25, 0.3, 0.4, 0.6, 0.8, 1.0, 1.4, 1.8, 2.2, 2.6, 3.0]));

    let ausloesezeit_i_o_groesser: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec![0.05, 0.07, 0.1, 0.15, 0.2, 0.25, 0.3, 0.4, 0.6, 0.8, 1.0, 1.4, 1.8, 2.2, 2.6, 3.0]));

    let s3_5_wahl: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec![0.9, 0.95, 1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.3, 1.35, 1.4, 1.45, 1.5, 1.55, 1.6, 1.65]));

    let ci_wahl: Rc<RefCell<Vec<&str>>> = Rc::new(RefCell::new(vec!["DMT", "NI", "EI", "VI", "LI", "RI", "HR", "FR", "NA", "NA", "NA", "NA", "NA", "NA", "NA", "NA"]));

    let io_groesser_wahl: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec! [0.1, 0.125, 0.15, 0.175, 0.2, 0.225, 0.25, 0.275, 0.3, 0.325, 0.35, 0.375, 0.4, 0.425, 0.45, 0.475]));

    let ce_wahl: Rc<RefCell<Vec<&str>>> = Rc::new(RefCell::new(vec!["DMT", "NI", "EI", "VI", "LI", "RI", "HR", "FR", "NA", "NA", "NA", "NA", "NA", "NA", "NA", "NA"]));

    let i_gg_wahl: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec! [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 18, 20]));

    let ausloesezeit_i_gg_wahl: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec![0.04, 0.07, 0.1, 0.15, 0.175, 0.2, 0.25, 0.3, 0.4, 0.6, 0.8, 1.0, 1.4, 1.8, 2.2, 2.6, 3.0]));
    
    let io_gg_wahl: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec! [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 18, 20]));

    let ausloesezeit_io_gg_wahl: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(vec! [0.04, 0.07, 0.1, 0.15, 0.175, 0.2, 0.25, 0.3, 0.4, 0.6, 0.8, 1.0, 1.4, 1.8, 2.2, 2.6, 3.0]));

    let dip1_wahl: Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let dip2_1_4_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let dip2_5_8_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let dip3_1_5_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let dip3_6_8_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let dip4_1_5_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let dip4_6_8_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let dip5_1_4_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let dip5_5_8_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let dip6_1_4_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let dip6_5_8_wahl:Rc<Cell<usize>> = Rc::new(Cell::new(0));

    let ct: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();

    let sw: Rc<Cell<usize>> = dip1_wahl.clone();


    let ct_wahl_1: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT1_toggle(move |ein:bool| {
        if ein == true {
            let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_1.borrow_mut();
            v.clear();
            v.extend([8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28]);
        }
    });

    let ct_wahl_2: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT2_toggle(move |ein:bool| {
        if ein == true {
            let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_2.borrow_mut();
            v.clear();
            v.extend([16, 18, 20, 22, 24, 26, 28, 30, 32, 34, 36, 40, 44, 48, 52, 56]);
        }
    });

    let ct_wahl_3: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT3_toggle(move |ein:bool| {
        if ein == true {
            let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_3.borrow_mut();
            v.clear();
            v.extend([32, 36, 40, 44, 48, 52, 56, 60, 64, 68, 72, 80, 88, 96, 104, 112]);
        }
    });

    let ct_wahl_4: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT4_toggle(move |ein:bool| {
        if ein == true {
            let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_4.borrow_mut();
            v.clear();
            v.extend([64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 160, 176, 192, 208, 224]);
        }
    });

    let ct_wahl_5: Rc<RefCell<Vec<i32>>> = ct_wahl.clone();
    ui.on_CT5_toggle(move |ein:bool| {
        if ein == true {
            let mut v: std::cell::RefMut<'_, Vec<i32>> = ct_wahl_5.borrow_mut();
            v.clear();
            v.extend([128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 228, 320, 352, 384, 416, 448]);
        }
    });

    let s3_5_wahl_on: Rc<RefCell<Vec<f32>>> = s3_5_wahl.clone();
    ui.on_S3_5_toggle(move |ein:bool| {
        if ein == true {
            println!("S3-5 an");
            let mut v: std::cell::RefMut<'_, Vec<f32>> = s3_5_wahl_on.borrow_mut();
            v.clear();
            v.extend([1.7, 1.75, 1.8, 1.85, 1.9, 1.95, 2.0, 2.05, 2.1, 2.15, 2.2, 2.25, 2.3, 2.4, 2.5]);
        } else {
            println!("S3-5 aus");
            let mut v: std::cell::RefMut<'_, Vec<f32>> = s3_5_wahl_on.borrow_mut();
            v.clear();
            v.extend([0.9, 0.95, 1.0, 1.05, 1.1, 1.15, 1.2, 1.25, 1.3, 1.35, 1.4, 1.45, 1.5, 1.55, 1.6, 1.65]);
        }
    });

    let io_groesser_wahl_on: Rc<RefCell<Vec<f32>>> = io_groesser_wahl.clone();
    ui.on_S4_5_toggle(move |ein:bool| {
        if ein == true {
            let mut v: std::cell::RefMut<'_, Vec<f32>> = io_groesser_wahl_on.borrow_mut();
            v.clear();
            v.extend([0.5, 0.525, 0.575, 0.6, 0.625, 0.65, 0.675, 0.7, 0.725, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0]);
        } else {
            let mut v: std::cell::RefMut<'_, Vec<f32>> = io_groesser_wahl_on.borrow_mut();
            v.clear();
            v.extend([0.1, 0.125, 0.15, 0.175, 0.2, 0.225, 0.25, 0.275, 0.3, 0.325, 0.35, 0.375, 0.4, 0.425, 0.45, 0.475]);
        }
    });


    let sw_s1 = dip1_wahl.clone();
    ui.on_S1_1_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip1_wahl.clone();
    ui.on_S1_2_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip1_wahl.clone();
    ui.on_S1_3_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip1_wahl.clone();
    ui.on_S1_4_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s1 = ui.as_weak();
    ui.on_update_s1_clicked(move || {
        let ui: AppWindow = ui_clone_s1.upgrade().unwrap();
            let idx: usize = sw.get();
            let werte: Ref<Vec<i32>> = ct.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_i_nenn(wert);
            }
    });



    let sw_s1 = dip2_1_4_wahl.clone();
    ui.on_S2_1_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip2_1_4_wahl.clone();
    ui.on_S2_2_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip2_1_4_wahl.clone();
    ui.on_S2_3_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip2_1_4_wahl.clone();
    ui.on_S2_4_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });
        let ui_clone_s2_1_4 = ui.as_weak();
        ui.on_update_s2_1_4_clicked(move || {
        let ui: AppWindow = ui_clone_s2_1_4.upgrade().unwrap();
            let idx: usize = dip2_1_4_wahl.get();
            let werte: Ref<Vec<f32>> = ausloesezeit_i_groesser.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_t_groesser(wert);
            }
    });

    let sw_s1 = dip2_5_8_wahl.clone();
    ui.on_S2_5_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip2_5_8_wahl.clone();
    ui.on_S2_6_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip2_5_8_wahl.clone();
    ui.on_S2_7_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip2_5_8_wahl.clone();
    ui.on_S2_8_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });
        let ui_clone_s2_5_8 = ui.as_weak();
        ui.on_update_s2_5_8_clicked(move || {
        let ui: AppWindow = ui_clone_s2_5_8.upgrade().unwrap();
            let idx: usize = dip2_5_8_wahl.get();
            let werte: Ref<Vec<f32>> = ausloesezeit_i_o_groesser.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_t_o_groesser(wert);
            }
    });



    let sw_s1 = dip3_1_5_wahl.clone();
    ui.on_S3_1_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip3_1_5_wahl.clone();
    ui.on_S3_2_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip3_1_5_wahl.clone();
    ui.on_S3_3_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip3_1_5_wahl.clone();
    ui.on_S3_4_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s3_1_5 = ui.as_weak();
        ui.on_update_s3_1_5_clicked(move || {
        let ui: AppWindow = ui_clone_s3_1_5.upgrade().unwrap();
            let idx: usize = dip3_1_5_wahl.get();
            let werte: Ref<Vec<f32>> = s3_5_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_i_groesser(wert);
            }
    });




    let sw_s2 = dip3_6_8_wahl.clone();
    ui.on_S3_6_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 1);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(1));
        }
    });

    let sw_s3 = dip3_6_8_wahl.clone();
    ui.on_S3_7_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 2);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(2));
        }
    });

    let sw_s4 = dip3_6_8_wahl.clone();
    ui.on_S3_8_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 4);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(4));
        }
    });
        let ui_clone_s3_6_8 = ui.as_weak();
        ui.on_update_s3_6_8_clicked(move || {
        let ui: AppWindow = ui_clone_s3_6_8.upgrade().unwrap();
            let idx: usize = dip3_6_8_wahl.get();
            let werte: Ref<Vec<&str>> = ci_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_ci_wahl(wert.into());
            }
    });



        let sw_s1 = dip4_1_5_wahl.clone();
    ui.on_S4_1_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip4_1_5_wahl.clone();
    ui.on_S4_2_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip4_1_5_wahl.clone();
    ui.on_S4_3_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip4_1_5_wahl.clone();
    ui.on_S4_4_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s4_1_5 = ui.as_weak();
        ui.on_update_s4_1_5_clicked(move || {
        let ui: AppWindow = ui_clone_s4_1_5.upgrade().unwrap();
            let idx: usize = dip4_1_5_wahl.get();
            let werte: Ref<Vec<f32>> = io_groesser_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_io_groesser(wert);
            }
    });

    let sw_s2 = dip4_6_8_wahl.clone();
    ui.on_S4_6_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 1);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(1));
        }
    });

    let sw_s3 = dip4_6_8_wahl.clone();
    ui.on_S4_7_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 2);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(2));
        }
    });

    let sw_s4 = dip4_6_8_wahl.clone();
    ui.on_S4_8_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 4);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(4));
        }
    });
        let ui_clone_s4_6_8 = ui.as_weak();
        ui.on_update_s4_6_8_clicked(move || {
        let ui: AppWindow = ui_clone_s4_6_8.upgrade().unwrap();
            let idx: usize = dip4_6_8_wahl.get();
            let werte: Ref<Vec<&str>> = ce_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_ce_wahl(wert.into());
            }
    });


    let sw_s1 = dip5_1_4_wahl.clone();
    ui.on_S5_1_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip5_1_4_wahl.clone();
    ui.on_S5_2_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip5_1_4_wahl.clone();
    ui.on_S5_3_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip5_1_4_wahl.clone();
    ui.on_S5_4_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s1 = ui.as_weak();
    ui.on_update_s5_1_4_clicked(move || {
        let ui: AppWindow = ui_clone_s1.upgrade().unwrap();
            let idx: usize = dip5_1_4_wahl.get();
            let werte: Ref<Vec<i32>> = i_gg_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_i_gg(wert);
            }
    });


    let sw_s1 = dip5_5_8_wahl.clone();
    ui.on_S5_5_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip5_5_8_wahl.clone();
    ui.on_S5_6_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip5_5_8_wahl.clone();
    ui.on_S5_7_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip5_5_8_wahl.clone();
    ui.on_S5_8_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s1 = ui.as_weak();
    ui.on_update_s5_5_8_clicked(move || {
        let ui: AppWindow = ui_clone_s1.upgrade().unwrap();
            let idx: usize = dip5_5_8_wahl.get();
            let werte: Ref<Vec<f32>> = ausloesezeit_i_gg_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_ausloesezeit_i_gg(wert);
            }
    });



    let sw_s1 = dip6_1_4_wahl.clone();
    ui.on_S6_1_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip6_1_4_wahl.clone();
    ui.on_S6_2_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip6_1_4_wahl.clone();
    ui.on_S6_3_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip6_1_4_wahl.clone();
    ui.on_S6_4_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s1 = ui.as_weak();
    ui.on_update_s6_1_4_clicked(move || {
        let ui: AppWindow = ui_clone_s1.upgrade().unwrap();
            let idx: usize = dip6_1_4_wahl.get();
            let werte: Ref<Vec<i32>> = io_gg_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_io_gg(wert);
            }
    });


    let sw_s1 = dip6_5_8_wahl.clone();
    ui.on_S6_5_toggle(move |ein:bool| {
        println!("S1 ein = {}, sw_s1 vorher = {}", ein, sw_s1.get());
        if ein == true {
            sw_s1.set(sw_s1.get() + 1);
        } else {
            sw_s1.set(sw_s1.get().saturating_sub(1));
        }
    });

    let sw_s2 = dip6_5_8_wahl.clone();
    ui.on_S6_6_toggle(move |ein:bool| {
        println!("S2 ein = {}, sw_s2 vorher = {}", ein, sw_s2.get());
        if ein == true {
            sw_s2.set(sw_s2.get() + 2);
        } else {
            sw_s2.set(sw_s2.get().saturating_sub(2));
        }
    });

    let sw_s3 = dip6_5_8_wahl.clone();
    ui.on_S6_7_toggle(move |ein:bool| {
        println!("S3 ein = {}, sw_s3 vorher = {}", ein, sw_s3.get());
        if ein == true {
            sw_s3.set(sw_s3.get() + 4);
        } else {
            sw_s3.set(sw_s3.get().saturating_sub(4));
        }
    });

    let sw_s4 = dip6_5_8_wahl.clone();
    ui.on_S6_8_toggle(move |ein:bool| {
        println!("S4 ein = {}, sw_s4 vorher = {}", ein, sw_s4.get());
        if ein == true {
            sw_s4.set(sw_s4.get() + 8);
        } else {
            sw_s4.set(sw_s4.get().saturating_sub(8));
        }
    });

    let ui_clone_s1 = ui.as_weak();
    ui.on_update_s6_5_8_clicked(move || {
        let ui: AppWindow = ui_clone_s1.upgrade().unwrap();
            let idx: usize = dip6_5_8_wahl.get();
            let werte: Ref<Vec<f32>> = ausloesezeit_io_gg_wahl.borrow();
            if let Some(&wert) = werte.get(idx) {
                ui.set_ausloesezeit_io_gg(wert);
            }
    });

    
    ui.run()?;

    Ok(())
}
