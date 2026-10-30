// Windows would show a console window without this; it costs nothing here.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    symbiot_app_lib::run()
}
