// 防止 Windows release build 跳出 console 視窗
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    zmud_ng_lib::run()
}
