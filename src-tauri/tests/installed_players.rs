//! Tests de la detección de reproductores instalados.

use std::fs;

use kiseki_anime_lib::player::installed::discover_players;
use tempfile::tempdir;

fn executable_name() -> &'static str {
    if cfg!(windows) {
        "mpv.exe"
    } else {
        "mpv"
    }
}

#[test]
fn finds_mpv_in_the_given_directories() {
    let dir = tempdir().expect("carpeta temporal");
    let executable = dir.path().join(executable_name());
    fs::write(&executable, b"").expect("ejecutable de prueba");

    let players = discover_players(&[dir.path().to_path_buf()]);

    assert_eq!(players.len(), 1);
    assert_eq!(players[0].name, "mpv");
    assert_eq!(players[0].path, executable.to_string_lossy());
}

#[test]
fn ignores_directories_without_a_player() {
    let dir = tempdir().expect("carpeta temporal");

    assert!(discover_players(&[dir.path().to_path_buf()]).is_empty());
}

#[test]
fn reports_each_player_once() {
    let dir = tempdir().expect("carpeta temporal");
    fs::write(dir.path().join(executable_name()), b"").expect("ejecutable de prueba");
    let dirs = vec![dir.path().to_path_buf(), dir.path().to_path_buf()];

    let players = discover_players(&dirs);

    assert_eq!(players.len(), 1);
}

#[test]
fn detects_mpv_net_as_an_alternative() {
    if !cfg!(windows) {
        return;
    }

    let dir = tempdir().expect("carpeta temporal");
    fs::write(dir.path().join("mpvnet.exe"), b"").expect("ejecutable de prueba");

    let players = discover_players(&[dir.path().to_path_buf()]);

    assert_eq!(players.len(), 1);
    assert_eq!(players[0].name, "mpv.net");
}
