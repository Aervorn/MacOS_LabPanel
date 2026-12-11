// Pas de console sous Windows en version publiée (sans effet sur macOS)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    labpanel_lib::run()
}
