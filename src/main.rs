use arboard::Clipboard;
use clap::{Parser, Subcommand};
use std::io::{self, IsTerminal, Read};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Copiar texto al clipboard
    Copy {
        /// Texto a copiar
        text: Option<String>,
        #[arg(long)]
        trim: bool,

        #[arg(long = "no-newline")]
        no_newline: bool,
    },
    /// Pegar texto del clipboard
    Paste,
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Copy {
            text,
            trim,
            no_newline,
        } => {
            let mut clipboard = Clipboard::new().expect("No se pudo acceder al clipboard");

            // Primero intentamos leer de stdin
            let mut input = String::new();
            let stdin = io::stdin();
            let is_pipe = !stdin.is_terminal();

            if is_pipe {
                stdin
                    .lock()
                    .read_to_string(&mut input)
                    .expect("Error leyendo stdin");
            } else if let Some(t) = text {
                input = t.clone(); // si no hay pipe, usamos el argumento
            }

            if *trim {
                input = input.trim().to_string();
            }

            if *no_newline {
                if input.ends_with("\n") {
                    input.pop();
                }
            }

            clipboard.set_text(input).expect("Error al copiar");
            println!("Texto copiado al clipboard!");
        }
        Commands::Paste => {
            let mut clipboard = Clipboard::new().expect("No se pudo acceder al clipboard");
            match clipboard.get_text() {
                Ok(text) => println!("{}", text),
                Err(_) => println!("Error al leer el clipboard"),
            }
        }
    }
}
