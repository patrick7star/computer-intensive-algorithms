#![allow(clippy::needless_return)]

// Biblioteca padrão do Rust:
// Minha biblioteca:
mod motor; 
mod banco;
mod menu;
mod caminho;

fn main() {
   menu::executa_menu_do_programa();
}

