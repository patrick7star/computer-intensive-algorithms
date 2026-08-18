#![allow(clippy::needless_return)]

// Biblioteca padrão do Rust:
use std::env::args;
use std::path::{PathBuf, Path};
use std::env::current_exe;
use std::convert::{AsRef};
use utilitarios::legivel::{tempo_legivel as Tempo};
use std::time::{Duration};


// Minha biblioteca:
mod motor; 
mod banco;
mod menu;


fn main() {
   // trabalhando na entrada de terminal...
   let mut entrada:Vec<String> = args().collect();
   // salva automaticamente pós-termino.
   let salvo_automatico = burla_prompt(&mut entrada);
   /* obtem a opção e o possível argumento e 
    * gera o melhor enum que trabalha em cima
    * dele. */
   let argumentos = menu::transforma(&entrada);

   /* Executa o menu, dado o tipo de argumento gerado anteriormente. */
   menu::menu(argumentos, salvo_automatico);
   // Criação de linque no repositório de linques. 
   match cria_um_linque_para_o_programa()
   {
      Ok(_) => 
         { println!("Um linque em LINKS foi criado com sucesso."); }
      Err(erro) => { 
         println!("[criação do linque]\n\t{}", erro); 
      }
   }
}

fn cria_um_linque_para_o_programa() -> std::io::Result<()>
{
   // Linque criado no repositório destinado para isso.
   if let Ok(local) = std::env::var("LINKS") 
   { 
      let caminho = Path::new(&local);
      let fonte = computa_caminho("target/release/primos");
      let destino = caminho.join("primos");
      let valor = 3600.0 / 2.0;
      let periodo = Duration::from_secs_f32(valor);

      if cfg!(debug_assertions)
      {
         let fmt_src = fonte.display();
         let fmt_dst = destino.display();
         println!("src: '{}'\ndst: '{}'\n", fmt_src, fmt_dst);
      }

      if let Ok(metadados) = std::fs::symlink_metadata(&destino)
      {
         if let Ok(criacao) = metadados.created() 
         {
            let decorrido = criacao.elapsed();
            let seg = decorrido.clone().unwrap().as_secs();

            println!("O linque foi criado há {}", Tempo(seg, true));

            if decorrido.unwrap() > periodo
            {
               println!("Hora de tentar excluir.");

               if let Ok(_) = std::fs::remove_file(&destino) 
                  { println!("O linque foi excluído com sucesso."); }
            }
         }
      }
      assert!(fonte.exists());
      std::os::unix::fs::symlink(fonte, destino)

   } else {
      let tipo = std::io::ErrorKind::Unsupported;
      let msg = "Falta o repositório de linques(LINKS) neste sistema.";

      Err(std::io::Error::new(tipo, msg))
   }   
}

// Se há um argumento para burlar prompt de confirmação.
fn burla_prompt(args:&mut Vec<String>) -> bool {
   // verificando confirmas em todos argumentos passados.
   for (indice, s) in args.iter().enumerate() {
      let arg = s.to_lowercase();
      let arg = arg.trim();
      if arg == "--sim" || arg == "--yes" { 
         // primeiro o remove.
         args.remove(indice);
         return true; 
      }
   }
   return false;
}

/* Computa o caminho ao diretório baseado no caminho do executável. */
fn computa_caminho<P>(extra: &P) -> PathBuf 
  where P: AsRef<Path> + ?Sized 
{
   match current_exe() 
   {
      Ok(mut path) => {
         // Aparando até à parte principal do crate(projeto).
         path.pop(); path.pop(); path.pop();
         // Adicionando subdiretórios extras ...
         path.push(extra);
         path
      } Err(erro) =>
         { panic!("erro: '{}'", erro); }
   }
}

