// Evita abrir una consola adicional en Windows en compilaciones de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    kiseki_anime_lib::run();
}
