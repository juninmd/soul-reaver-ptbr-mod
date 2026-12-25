//! Locates the Steam Classic installation without asking the user.

use std::path::{Path, PathBuf};

const GAME_DIR: [&str; 3] = ["steamapps", "common", "Legacy of Kain Soul Reaver"];
const STEAM_ROOTS: [&str; 5] = [
    r"C:\Program Files (x86)\Steam",
    r"C:\Program Files\Steam",
    r"C:\SteamLibrary",
    r"D:\SteamLibrary",
    r"E:\SteamLibrary",
];

/// Library folders declared in Steam's `libraryfolders.vdf`.
///
/// Only the `"path"` entries matter, so a line scan is enough and avoids a
/// VDF parser: `"path" "D:\\SteamLibrary"`.
fn library_paths(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| {
            let mut quoted = line.split('"').skip(1).step_by(2);
            (quoted.next()? == "path").then(|| quoted.next())?
        })
        .filter(|path| !path.is_empty())
        .map(|path| PathBuf::from(path.replace(r"\\", r"\")))
        .collect()
}

/// Steam writes its own folder with forward slashes: `d:/jogos/steam`.
#[cfg(any(windows, test))]
fn steam_folder(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    (!value.is_empty()).then(|| PathBuf::from(value.replace('/', r"\")))
}

/// Where Steam says it is installed, whatever the drive or folder name.
#[cfg(windows)]
fn registered_steam() -> Option<PathBuf> {
    let key = windows_registry::CURRENT_USER
        .open(r"Software\Valve\Steam")
        .ok()?;
    steam_folder(&key.get_string("SteamPath").ok()?)
}

#[cfg(not(windows))]
fn registered_steam() -> Option<PathBuf> {
    None
}

/// First of `steam_roots` whose libraries hold the game: the libraries each
/// root declares come before the roots themselves.
fn find_game(steam_roots: &[PathBuf]) -> Option<PathBuf> {
    let declared = steam_roots.iter().flat_map(|root| {
        std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf"))
            .map(|vdf| library_paths(&vdf))
            .unwrap_or_default()
    });
    declared
        .chain(steam_roots.iter().cloned())
        .find_map(|library| has_game(&library))
}

fn has_game(library: &Path) -> Option<PathBuf> {
    let game = GAME_DIR
        .iter()
        .fold(library.to_path_buf(), |path, part| path.join(part));
    game.join("kain2.exe").is_file().then_some(game)
}

/// First Steam library that contains the game. The folder in the Windows
/// registry comes first, then the conventional locations.
pub fn detect_game() -> Option<String> {
    let roots: Vec<PathBuf> = registered_steam()
        .into_iter()
        .chain(STEAM_ROOTS.iter().map(PathBuf::from))
        .collect();
    find_game(&roots).map(|game| game.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_paths_reads_every_declared_library_and_unescapes_separators() {
        let vdf = r#"
"libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
		"apps"
		{
			"224920"		"1234"
		}
	}
	"1"
	{
		"path"		"F:\\Jogos\\SteamLibrary"
	}
	"2"
	{
		"path"		""
	}
}"#;
        assert_eq!(
            library_paths(vdf),
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"F:\Jogos\SteamLibrary"),
            ]
        );
        assert!(library_paths("\"label\"\t\"path\"").is_empty());
    }

    #[test]
    fn a_library_counts_only_when_it_holds_the_executable() {
        let library = tempfile::tempdir().unwrap();
        assert_eq!(has_game(library.path()), None);
        let game = GAME_DIR
            .iter()
            .fold(library.path().to_path_buf(), |path, part| path.join(part));
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("kain2.exe"), b"fixture").unwrap();
        assert_eq!(has_game(library.path()), Some(game));
    }
    #[test]
    fn the_registered_folder_is_read_with_windows_separators() {
        assert_eq!(
            steam_folder("g:/jogos/steam"),
            Some(PathBuf::from(r"g:\jogos\steam"))
        );
        assert_eq!(steam_folder("  "), None);
    }

    #[test]
    fn a_game_is_found_in_a_library_declared_by_an_unconventional_steam_folder() {
        let disk = tempfile::tempdir().unwrap();
        let steam = disk.path().join("meu steam");
        let library = disk.path().join("biblioteca");
        let game = GAME_DIR
            .iter()
            .fold(library.clone(), |path, part| path.join(part));
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(steam.join("steamapps")).unwrap();
        std::fs::write(game.join("kain2.exe"), b"fixture").unwrap();
        assert_eq!(find_game(std::slice::from_ref(&steam)), None);

        std::fs::write(
            steam.join("steamapps").join("libraryfolders.vdf"),
            format!("\"path\"\t\t\"{}\"", library.display()),
        )
        .unwrap();
        assert_eq!(find_game(&[steam]), Some(game));
    }
}
