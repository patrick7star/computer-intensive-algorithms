// Bibliotec padrão do Rust:
use std::env::current_exe;
use std::ffi::{OsStr};
use std::path::{Path, PathBuf};
use std::io;
// Biblioteca externas:

// Este é o referência do caminho, sempre cheque se está correto.
const PROJETO: &str = "computer-intensive-algorithms";


/* Computa o caminho do diretório do projeto, então anexa o resto do caminho
 * dado. Entretanto, é um método diferente do que já tem deste tipo de 
 * função aqui. */
pub fn computa_caminho<P: AsRef<Path>>(complemento: P) 
  -> io::Result<PathBuf>
{
   let mut caminho = current_exe()?;
   let bate = OsStr::new(PROJETO);
   let mut base = caminho.file_name();

   while base != Some(&bate) { 
      caminho.pop(); 
      base = caminho.file_name();
   }
   Ok(caminho.join(complemento))
}

// Mesmo que acima, porém presupõe tudo correto para tal.
pub fn computa_caminho_unchecked<P: AsRef<Path>>(complemento: P) -> PathBuf
   { computa_caminho(complemento).unwrap() }


#[cfg(test)]
mod tests {
   use super::{computa_caminho_unchecked, };

   #[test]
   fn simples_visualizacao_do_resultado()
   { 
      let pathname = computa_caminho_unchecked("primos");
      let fmt = pathname.display();

      println!("{}", fmt); 
   }
}
