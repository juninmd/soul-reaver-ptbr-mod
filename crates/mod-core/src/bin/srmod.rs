//! Command line for inspecting, applying and restoring each mod component.
//!
//! Success prints JSON on stdout. A failed operation prints its message on
//! stderr and exits 1; a mistyped command line exits 2 before touching anything.

use soul_reaver_mod_core::{
    apply_package, assets, external, graphics, inspect_components, inspect_game, restore_game,
};
use std::path::Path;

struct Command {
    name: &'static str,
    arguments: &'static [&'static str],
    /// Optional trailing switch, accepted bare or with `--`.
    switch: Option<&'static str>,
    summary: &'static str,
}

const fn command(
    name: &'static str,
    arguments: &'static [&'static str],
    summary: &'static str,
) -> Command {
    Command {
        name,
        arguments,
        switch: None,
        summary,
    }
}

const WITH_BACKUPS: &[&str] = &["JOGO", "MANIFESTO", "BACKUPS"];

/// Commands that only read the installation, listed apart from the ones that change it.
const READING: [Command; 2] = [
    command(
        "inspect",
        &["JOGO"],
        "mostra a versão do jogo e o estado das vozes",
    ),
    command(
        "components",
        &["JOGO"],
        "mostra o estado de todos os componentes",
    ),
];

const WRITING: [Command; 12] = [
    command("apply", &["JOGO", "MANIFESTO"], "instala as vozes"),
    command("restore", &["JOGO"], "devolve as vozes originais"),
    command("assets-apply", WITH_BACKUPS, "instala menus e legendas"),
    command(
        "assets-restore",
        &["JOGO"],
        "devolve menus e legendas originais",
    ),
    command("video-apply", WITH_BACKUPS, "instala os vídeos"),
    command("video-restore", &["JOGO"], "devolve os vídeos originais"),
    Command {
        name: "graphics-apply",
        arguments: &["JOGO", "PASTA_GRAPHICS"],
        switch: Some("widescreen"),
        summary: "instala o dgVoodoo, com ou sem widescreen",
    },
    command(
        "graphics-restore",
        &["JOGO"],
        "remove o dgVoodoo e o widescreen",
    ),
    command(
        "textures-apply",
        WITH_BACKUPS,
        "instala as texturas (experimental)",
    ),
    command(
        "textures-restore",
        &["JOGO"],
        "devolve as texturas originais",
    ),
    command(
        "ui-apply",
        WITH_BACKUPS,
        "instala a interface (experimental)",
    ),
    command("ui-restore", &["JOGO"], "devolve a interface original"),
];

impl Command {
    fn usage(&self) -> String {
        let mut usage = self.name.to_string();
        for argument in self.arguments {
            usage.push_str(&format!(" <{argument}>"));
        }
        if let Some(switch) = self.switch {
            usage.push_str(&format!(" [{switch}]"));
        }
        usage
    }

    /// Splits the positional arguments from the switch, or says what is wrong.
    fn parse<'a>(&self, given: &'a [String]) -> Result<(Vec<&'a Path>, bool), String> {
        let mut positional = Vec::new();
        let mut switched = false;
        for value in given {
            if positional.len() < self.arguments.len() && !value.starts_with("--") {
                positional.push(Path::new(value.as_str()));
            } else if !switched
                && self.switch.is_some()
                && Some(value.strip_prefix("--").unwrap_or(value)) == self.switch
            {
                switched = true;
            } else {
                return Err(format!("argumento não reconhecido: '{value}'"));
            }
        }
        match self.arguments.get(positional.len()) {
            Some(missing) => Err(format!("faltou <{missing}>")),
            None => Ok((positional, switched)),
        }
    }
}

fn commands() -> impl Iterator<Item = &'static Command> {
    READING.iter().chain(WRITING.iter())
}

fn help() -> String {
    let width = commands()
        .map(|command| command.usage().chars().count())
        .max()
        .unwrap_or_default();
    let list = |commands: &[Command]| -> String {
        commands
            .iter()
            .map(|command| format!("  {:<width$}  {}\n", command.usage(), command.summary))
            .collect()
    };
    format!(
        "srmod {}: dublagem e tradução PT-BR de Legacy of Kain: Soul Reaver\n\n\
         Uso: srmod <comando> [argumentos]\n\n\
         Só leem a instalação:\n{}\n\
         Modificam a instalação (use uma cópia de teste):\n{}\n\
         JOGO       pasta que contém kain2.exe\n\
         MANIFESTO  arquivo .json do componente no pacote do mod\n\
         BACKUPS    pasta fora do jogo onde os originais são guardados\n\n\
         O resultado sai em JSON. Código de saída: 0 certo, 1 falha na operação, 2 comando errado.\n",
        env!("CARGO_PKG_VERSION"),
        list(&READING),
        list(&WRITING),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(name) = args.first() else {
        eprint!("{}", help());
        std::process::exit(2);
    };
    if matches!(name.as_str(), "help" | "--help" | "-h") {
        print!("{}", help());
        return;
    }
    if matches!(name.as_str(), "--version" | "-V") {
        println!("srmod {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let Some(command) = commands().find(|command| command.name == name) else {
        usage_error(&format!("comando desconhecido: '{name}'"), None);
    };
    let rest = &args[1..];
    if rest.iter().any(|value| value == "--help" || value == "-h") {
        println!("Uso: srmod {}\n\n{}", command.usage(), command.summary);
        return;
    }
    match command.parse(rest) {
        Ok((paths, switched)) => run(command.name, &paths, switched),
        Err(problem) => usage_error(&format!("{}: {problem}", command.name), Some(command)),
    }
}

fn usage_error(problem: &str, command: Option<&Command>) -> ! {
    eprintln!("Erro: {problem}");
    if let Some(command) = command {
        eprintln!("Uso: srmod {}", command.usage());
    }
    eprintln!("Veja todos os comandos com: srmod --help");
    std::process::exit(2);
}

/// `paths` has exactly the arguments the command declares.
fn run(name: &str, paths: &[&Path], widescreen: bool) {
    let progress = |message: &str| eprintln!("{message}");
    let game = paths[0];
    let restore_asset = |component| finish(assets::restore_component(game, component, progress));
    let restore_external = |component| finish(external::restore(game, component, progress));
    match name {
        "inspect" => finish(inspect_game(game)),
        "components" => finish(inspect_components(game)),
        "apply" => finish(apply_package(game, paths[1], progress)),
        "restore" => finish(restore_game(game, progress)),
        "assets-apply" => finish(assets::apply(game, paths[1], paths[2], progress)),
        "assets-restore" => restore_asset(&assets::LOCALIZATION),
        "video-apply" => finish(assets::apply_component(
            game,
            &assets::VIDEO,
            paths[1],
            paths[2],
            progress,
        )),
        "video-restore" => restore_asset(&assets::VIDEO),
        "graphics-apply" => {
            let request = graphics::Request {
                widescreen,
                render: graphics::RenderOptions::default(),
            };
            finish(graphics::apply(game, paths[1], request, progress));
        }
        "graphics-restore" => finish(graphics::restore(game, progress)),
        "textures-apply" => finish(external::apply(
            game,
            &external::TEXTURES,
            paths[1],
            paths[2],
            progress,
        )),
        "textures-restore" => restore_external(&external::TEXTURES),
        "ui-apply" => finish(external::apply(
            game,
            &external::UI,
            paths[1],
            paths[2],
            progress,
        )),
        "ui-restore" => restore_external(&external::UI),
        _ => unreachable!("every listed command is handled"),
    }
}

fn finish<T: serde::Serialize>(result: Result<T, String>) {
    match result {
        Ok(value) => match serde_json::to_string(&value) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("failed to serialize result: {error}");
                std::process::exit(1);
            }
        },
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}
